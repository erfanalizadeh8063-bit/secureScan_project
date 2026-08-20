# Testing and validation

These commands document the current validation process; they do not imply complete test coverage.

## Backend

```bash
cd backend
cargo test --all --release
```

Additional checks:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
```

Important areas for future coverage include error handling, authentication, persistence, queue transitions, and safe target validation.

The current unit-test foundation covers URL normalization, HTML/header analysis,
blocked hostnames, and blocked IP ranges. These tests require no database,
external network access, or Docker environment. Database-backed API behavior,
DNS rebinding behavior, redirects, and outbound-request behavior still need
integration coverage.

## Frontend

```bash
cd frontend
npm ci
npm run build
```

The production build runs TypeScript compilation and Vite bundling. The frontend does not currently define a unit-test command.

### Dependency audit status

The current Vite 5 and React Router 6 dependency tree has four accepted audit
findings (three moderate and one high). Available automated remediations require
breaking upgrades to Vite 8 and React Router 7, so these findings are deferred
technical debt pending a dedicated migration and regression-testing phase. Do
not use `npm audit fix --force` as a routine cleanup step.

## Docker

```bash
docker compose config
docker compose --profile dev up --build postgres-dev backend-dev frontend-dev
```

Expected endpoints:

- Frontend: `http://localhost:5173`
- Backend: `http://localhost:7001`
- Health: `http://localhost:7001/healthz`
- API health: `http://localhost:7001/api/health`

Stop with `docker compose --profile dev down`. Do not add `--volumes` unless deleting local database data is intentional.

## Manual smoke test

1. Confirm the frontend and health endpoints load.
2. Register or log in.
3. Submit a URL that you own or are authorized to test.
4. Confirm its status progresses and the result persists.
5. Confirm history and detail views display the record.
6. Confirm invalid URLs are rejected.

## Security validation

The consolidated security workflow includes CodeQL, Cargo Audit, dependency validation, and container scanning. Successful builds and security tools reduce risk but do not prove that the application or a scanned target is secure.

### Deferred Rust advisories

The backend has been migrated to SQLx 0.8.6 with explicit PostgreSQL-only
features. The migration was validated with formatting, release build, release
tests, dependency-tree inspection, and `cargo audit`. Database-backed behavior
still requires a reachable local PostgreSQL instance for integration testing.

`cargo audit` continues to report two known upstream advisories that require
dedicated dependency work rather than compatible lockfile updates:

- `RUSTSEC-2026-0258`: `h2` 0.3 is retained through the current Actix dependency line.
- `RUSTSEC-2023-0071`: RSA 0.9.9 is recorded through SQLx's optional dependency graph and has no fixed release.

These findings are deferred, not suppressed or ignored. The security workflow
continues to report them until the required dependency migrations are completed.

The audit also emits non-failing warnings for unmaintained `fxhash` through
`scraper` (`RUSTSEC-2025-0057`) and `rand` 0.8.5 through transitive build/runtime
dependencies (`RUSTSEC-2026-0097`). These remain visible for upstream tracking.
