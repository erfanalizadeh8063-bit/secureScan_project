
# SecuraScan Backend (Rust + Actix Web)

A production-minded MVP backend for the SecuraScan UI.

## Features (MVP)
- Actix-web HTTP API
- CORS for local frontend dev
- In-memory queue + worker (Tokio) for scan jobs
- Endpoints:
  - `GET /api/health`
  - `POST /api/scans` `{ "url": "https://example.com" }` → `{ scan_id, status, url }`
  - `GET /api/scans` → persisted scan summaries
  - `GET /api/scans/{id}` → scan status, headers, findings, and completion time
  - `POST /api/auth/register` and `POST /api/auth/login`

> The `/api/scans` flow performs real, non-invasive HTTP analysis. It inspects response status, selected security headers, HTTPS usage, forms, and generator metadata. This focused heuristic analysis is not comprehensive vulnerability scanning or penetration testing.

## Run
```bash
# 1) Create .env (or copy defaults)
cp .env.example .env

# 2) Start server
cargo run
```

Server listens on `BIND_ADDR` (default `0.0.0.0:8080`). Configure allowed
frontend origins with comma-separated `ALLOWED_ORIGIN` or `FRONT_ORIGIN`.
`RESPONSE_BODY_LIMIT_BYTES` defaults to 2 MiB.

## Frontend Integration
From your React/Vite app:
```ts
// start scan
const res = await fetch("http://localhost:8080/api/scans", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ url: "https://example.com" }),
});
const { scan_id } = await res.json();

// poll status
const st = await fetch("http://localhost:8080/api/scans/" + scan_id).then(r => r.json());
```

## Current limitations and next steps
- Expand automated tests for scanner and API behavior
- Strengthen target validation against DNS rebinding with network-level controls
- Add rate limiting, per-user quotas, and operational monitoring
- Improve structured findings and error reporting
