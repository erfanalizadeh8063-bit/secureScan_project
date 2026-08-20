# SecuraScan

SecuraScan is a full-stack web security scanning MVP that performs non-invasive HTTP analysis against user-supplied URLs. It combines a Rust API and asynchronous workers with a React dashboard and PostgreSQL persistence.

> **Status:** MVP / active development. SecuraScan performs real HTTP requests and focused heuristic checks. It is not a comprehensive vulnerability scanner or a substitute for a professional security assessment.

<!-- Screenshot placeholder: add a current dashboard screenshot before featuring the project. -->

## Overview

SecuraScan demonstrates a complete scanning workflow: accept and validate a target URL, persist a queued scan, process it asynchronously, analyze the HTTP response, save findings, and present the result in a browser. The project showcases API design, background work, persistence, authentication, containerized development, and security-focused UX.

## Current project status

The primary MVP flow is implemented:

1. A user submits a URL through the frontend or API.
2. The backend validates it and creates a PostgreSQL record.
3. A Tokio-backed worker processes the queued job.
4. The worker makes a real HTTP request and applies basic heuristics.
5. Findings and response metadata are stored and displayed in the UI.

Test coverage, authentication, and deployment consolidation remain in progress.

## Features

- Real, non-invasive HTTP analysis
- Asynchronous scan queue with bounded worker concurrency
- PostgreSQL persistence through SQLx
- Scan status, history, detail, and results views
- Registration and authentication endpoints
- React and TypeScript dashboard
- Docker-based local development
- Health and readiness endpoints
- Automated build and security workflows

## What the scanner currently checks

- Final HTTP status and response headers
- Non-success response statuses
- Whether the target uses HTTPS
- Missing Content-Security-Policy
- Missing X-Frame-Options
- Missing X-XSS-Protection
- Missing Strict-Transport-Security
- Missing X-Content-Type-Options
- Missing Referrer-Policy
- Number of HTML forms in the returned page
- Exposed HTML generator metadata

These are lightweight heuristics. A clean result does not mean that a target is secure.

## Current limitations

SecuraScan does not provide comprehensive vulnerability scanning, penetration testing, CVE detection, TLS grading, site crawling, exploitation, or complete OWASP coverage. The current analyzer evaluates one HTTP response for each submitted target.

The backend rejects local, private, link-local, and common cloud-metadata targets,
revalidates redirect destinations, and limits downloaded response bodies. These
controls reduce SSRF and resource-exhaustion risk but do not eliminate DNS
rebinding or replace network-level egress controls. Public use also requires
authentication, rate limits, quotas, and operational monitoring.

## Architecture

```mermaid
flowchart LR
    U[Browser] --> F[React frontend]
    F -->|REST API| B[Actix Web backend]
    B --> D[(PostgreSQL)]
    B --> Q[Tokio scan queue]
    Q --> W[Scan workers]
    W -->|Authorized HTTP request| T[Target website]
    W --> D
```

See [docs/architecture.md](docs/architecture.md) for the scan lifecycle and trust boundaries.

## Technology stack

- **Backend:** Rust, Actix Web, Tokio, SQLx, Reqwest, Scraper, Argon2
- **Frontend:** React 18, TypeScript, Vite, React Router, Tailwind CSS
- **Data:** PostgreSQL
- **Infrastructure:** Docker Compose, Nginx, GitHub Actions, CodeQL, Trivy, Render configuration

## Docker quick start

Prerequisites: Git and Docker with Docker Compose.

```bash
git clone https://github.com/erfanalizadeh8063-bit/secureScan_project.git
cd secureScan_project
docker compose --profile dev up --build postgres-dev backend-dev frontend-dev
```

Default development endpoints:

- Frontend: <http://localhost:5173>
- Backend: <http://localhost:7001>
- Health: <http://localhost:7001/healthz>

The development profile supplies the local database connection and frontend API URL. Review the checked-in `.env.example` files before configuring a non-Docker environment. Never commit real credentials.

Stop the environment with:

```bash
docker compose --profile dev down
```

## Testing

Backend tests:

```bash
cd backend
cargo test --all --release
```

Frontend production build:

```bash
cd frontend
npm ci
npm run build
```

See [docs/testing.md](docs/testing.md) for additional validation and smoke-test guidance.

## Responsible use

Only scan systems that you own or have explicit permission to test. Even non-invasive automated requests can create load, trigger monitoring, or violate service terms.

SecuraScan provides no guarantee that it will identify every security issue. Treat its findings as informational and verify security decisions independently. See [SECURITY.md](SECURITY.md) for reporting guidance.

## Roadmap

- Expand unit and integration test coverage
- Strengthen outbound validation with DNS pinning and network-level egress controls
- Add rate limits, per-user quotas, and operational monitoring
- Harden CI checks and simplify the remaining deployment workflows
- Improve structured findings and error reporting
- Add accessible screenshots and a short demo
- Document the API and deployment process
- Evaluate additional passive checks without overstating coverage

## License

SecuraScan is available under the [MIT License](LICENSE).
