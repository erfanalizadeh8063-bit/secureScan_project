
# SecuraScan Backend (Rust + Actix Web)

A production-minded MVP backend for the SecuraScan UI.

## Features (MVP)
- Actix-web HTTP API
- CORS for local frontend dev
- In-memory queue + worker (Tokio) for scan jobs
- Endpoints:
  - `GET /api/health`
  - `POST /api/scans` { target_url } → { scan_id, status }
  - `GET /api/scans/{id}` → { id, target_url, status, findings }

> The primary `/api/scans` flow performs real, non-invasive HTTP analysis. It inspects response status, selected security headers, HTTPS usage, forms, and generator metadata. This focused heuristic analysis is not comprehensive vulnerability scanning or penetration testing. A separate legacy `/scan` mock endpoint remains for early-beta compatibility.

## Run
```bash
# 1) Create .env (or copy defaults)
cp .env.example .env

# 2) Start server
cargo run
```

Server listens on `BIND_ADDR` (default `0.0.0.0:8080`). Frontend origin allowed via `ALLOWED_ORIGINS`.

## Frontend Integration
From your React/Vite app:
```ts
// start scan
const res = await fetch("http://localhost:8080/api/scans", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ target_url: "https://example.com" }),
});
const { scan_id } = await res.json();

// poll status
const st = await fetch("http://localhost:8080/api/scans/" + scan_id).then(r => r.json());
```

## Current limitations and next steps
- Expand automated tests for scanner and API behavior
- Harden target validation against private-network access and redirect abuse
- Add rate limiting, quotas, and response-size limits
- Remove or isolate the legacy mock endpoint
- Improve structured findings and error reporting
