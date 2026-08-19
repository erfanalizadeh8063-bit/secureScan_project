# SecuraScan architecture

## System overview

SecuraScan separates the browser interface, API, asynchronous workers, and persistent data store.

```mermaid
flowchart LR
    U[Browser] --> F[React + TypeScript frontend]
    F -->|REST/JSON| B[Actix Web backend]
    B --> AU[Authentication handlers]
    B --> DB[(PostgreSQL)]
    B --> Q[Tokio MPSC queue]
    Q --> W[Concurrent scan workers]
    W -->|HTTP GET| T[Authorized target]
    W --> DB
```

## Components

### Frontend

The React frontend provides landing, registration, login, dashboard, live-scan, history, scan-detail, and result views. `VITE_API_BASE` selects the backend origin.

### Backend API

The Actix Web backend exposes health, readiness, authentication, scan, and webhook routes. The primary scan endpoints are:

- `POST /api/scans` — create and enqueue a scan
- `GET /api/scans` — list scan records
- `GET /api/scans/{id}` — retrieve a scan and its latest result

A legacy `POST /scan` mock endpoint remains for early-beta compatibility and does not run the HTTP analyzer.

### Queue and workers

A bounded Tokio MPSC channel receives scan jobs. Workers run under a semaphore, update scan status, call the analyzer, store results, and mark each job completed or failed.

### HTTP analyzer

Reqwest performs a bounded HTTP GET with a timeout and redirect limit. The analyzer records status and headers, then checks HTTPS usage, selected security headers, forms, and generator metadata. It does not crawl, exploit vulnerabilities, detect CVEs, grade TLS, or provide complete OWASP coverage.

### Persistence

SQLx manages PostgreSQL access. Migrations define scan, scan-result, and user records.

## Scan lifecycle

```mermaid
sequenceDiagram
    participant User
    participant API
    participant Database
    participant Queue
    participant Worker
    participant Target
    User->>API: POST /api/scans
    API->>API: Validate URL syntax
    API->>Database: Insert queued scan
    API->>Queue: Enqueue job
    Queue->>Worker: Dispatch job
    Worker->>Database: Mark running
    Worker->>Target: Bounded HTTP GET
    Target-->>Worker: Response
    Worker->>Worker: Apply heuristics
    Worker->>Database: Store result and final status
```

## Trust boundaries and risks

The browser, backend, database, deployment provider, and target are separate trust boundaries. Submitted URLs and remote responses are untrusted.

Before unrestricted public operation, SecuraScan needs stronger controls for private-network access, cloud metadata endpoints, DNS rebinding, redirect abuse, oversized responses, repeated requests, and slow targets. Logs must avoid credentials and sensitive request data.

## Deployment

The repository contains Docker, Nginx, GitHub Actions, and Render configuration. Several deployment workflows overlap and are scheduled for a later review; Phase 1 does not change deployment behavior.
