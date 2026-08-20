# Deployment checklist

SecuraScan is an active-development MVP. Deployment is intentionally manual:
`render.yaml` has automatic deployment disabled, and the production deployment
workflow runs only through `workflow_dispatch`.

Do not expose the scanner publicly until authentication, rate limiting,
network-level egress restrictions, and operational monitoring are configured.
The application-level SSRF checks are defense in depth, not a complete sandbox.

## Required configuration

Backend:

- `DATABASE_URL`: PostgreSQL connection string
- `BIND_ADDR`: normally `0.0.0.0:8080`
- `ALLOWED_ORIGIN` or `FRONT_ORIGIN`: comma-separated frontend origins
- `WORKER_CONCURRENCY`: bounded worker count; default `4`
- `HTTP_TIMEOUT_MS`: outbound request timeout; default `10000`
- `RESPONSE_BODY_LIMIT_BYTES`: downloaded-body limit; default `2097152`
- `GITHUB_WEBHOOK_SECRET`: required only when enabling the GitHub webhook

Frontend build:

- `VITE_API_BASE`: public backend origin, embedded at build time

GitHub Actions deployment hooks, if manual Render deployment is used:

- `RENDER_BACKEND_DEPLOY_HOOK`
- `RENDER_FRONTEND_DEPLOY_HOOK`
- `RENDER_BACKEND_URL`
- `RENDER_FRONTEND_URL`

Store production values in the deployment platform or GitHub Secrets, never in
the repository.

## Pre-deployment gates

1. Confirm the intended commit and environment.
2. Require successful CI, CodeQL, Gitleaks, Docker builds, and Trivy scans.
3. Review all unresolved dependency advisories.
4. Confirm PostgreSQL backup and migration rollback procedures.
5. Configure outbound network restrictions blocking private and metadata ranges.
6. Configure authentication, rate limits, quotas, logging, and alerting.
7. Build the frontend with the correct `VITE_API_BASE`.
8. Manually run the production deployment workflow or deploy from Render.

## Post-deployment verification

```bash
curl -fsS https://api.example.invalid/healthz
curl -fsS https://api.example.invalid/ready
curl -I https://frontend.example.invalid/
```

Then perform the authorized smoke test described in [testing.md](testing.md).
Confirm that local, private, link-local, and metadata targets are rejected and
that no real credentials or target URLs appear in logs.

## Rollback

Redeploy the last known-good image or commit through the deployment provider.
Do not roll back database migrations without reviewing their down scripts and
preserving production data.
