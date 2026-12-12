# Phase 01 plan: full-stack foundation

**Status:** Approved 2026-12-12 (D-015), extended by P002 on 2026-12-13 (D-016). Progress is in [PROJECT_STATUS](../10-project-governance/PROJECT_STATUS.md).

## Objective

A small, tested skeleton in which a browser page gets live data from the Rust API, and the API reads it from PostgreSQL. Automated checks protect every later change.

## Scope

In: repository structure, frontend and backend skeletons, local PostgreSQL, migrations, configuration, health checks, one connectivity page, tests, CI, security baseline, developer instructions.

Out: login, business tables, dashboards, design system, tenant tables, email, payments, deployment. The status page is a developer tool, not the start of the product interface.

## Approvals requested

Approving this plan approves D-101, D-102, D-104, D-105, D-106, D-115 and D-117. These are recommended in the [decision log](../10-project-governance/DECISION_LOG.md). D-103, tenant isolation, is prepared for but implemented in P03.

## Before starting

| Item | State on 2026-12-12 | Action |
|---|---|---|
| Docker Desktop | Installed, but its engine would not start | Owner repairs it, or approves a native PostgreSQL install |
| Node.js | 22.16.0; some tools need a newer version | Install Node.js 24 LTS |
| Rust | 1.96.1 stable, MSVC | Ready |
| SQLx and audit commands | Installed | Confirm versions match |
| GitHub CLI | Not installed | Optional |
| Folder path | Contains an apostrophe and a space | Move to a plain path, such as `Documents\tick-events` (GAP-005) |

## Milestones

Each is one or more small pull requests, finished and reviewed before the next.

### P01-M1 Repository and tools

- Root `package.json` with npm workspaces, `.nvmrc`, `rust-toolchain.toml`, formatters and linters.
- Rust workspace in `backend/`.
- Pin dependencies after a compatibility check of Axum, tower-http, utoipa and TypeScript 7 tooling.
- **Done when** a fresh clone installs, lints and builds with the documented commands.

### P01-M2 Backend skeleton

- `server` crate with `api` and `migrate` commands; `core` crate with configuration, errors, logging and request IDs.
- Typed configuration that stops startup with a clear message when a value is missing, and never prints secret values.
- Graceful shutdown, timeouts, body size limit, security headers.
- `GET /health/live`.
- **Done when** unit tests pass and a missing variable gives a clear failure.

### P01-M3 Database

- `compose.yaml` with PostgreSQL, bound to localhost only.
- Two roles, migrator and application, from the first migration. The application checks that its role is not privileged.
- First migration: only what proves the process works, such as `uuidv7` support and a `system_info` table.
- `GET /health/ready` checks the connection and schema version.
- **Done when** migrations run on an empty database, run again without change, and readiness fails when the database stops.

### P01-M4 Frontend skeleton

- Vite, React and strict TypeScript; router; query client; error boundary; not-found page.
- A `/system-status` page, in development and staging only.
- Text goes through a small message file, ready for the translation library in P02.
- **Done when** the page builds and renders at 320px.

### P01-M5 End-to-end connection

- `GET /api/v1/system/status` returns data read from PostgreSQL.
- OpenAPI generated from Rust; TypeScript types generated from it.
- The status page shows loading, success and failure states from the real API.
- Development uses the Vite proxy, so browser and API share an origin.
- **Done when** a browser test sees the database value on the page, and a failure message after the API stops.

### P01-M6 Shared foundations

- `Money` type: integer minor units, currency, checked arithmetic, 0, 2 and 3 decimal tests.
- `Clock` and identifier helpers that tests can control.
- **Done when** generated tests prove no precision loss. Nothing else is added in advance.

### P01-M7 Continuous integration

- GitHub Actions for every pull request: format, lint, build, unit and integration tests with PostgreSQL, browser tests, generated-code check, dependency, licence and secret scans.
- Least permissions; actions pinned to commits.
- **Done when** a deliberate failure of each kind blocks a trial pull request.

### P01-M8 Documentation and review

- Update README, CLAUDE.md commands, architecture, test evidence, status and handover.
- A Dockerfile that builds and runs locally as a non-root user. Nothing is deployed.
- **Done when** the Phase 01 completion report is submitted.

## Environment variables

| Name | Used by | Secret | Example |
|---|---|---|---|
| `APP_ENV` | Backend | No | `development` |
| `PORT` | Backend | No | `8080` |
| `DATABASE_URL` | Backend, application role | Yes | Local value only |
| `MIGRATION_DATABASE_URL` | Migrate command | Yes | Local value only |
| `DATABASE_MAX_CONNECTIONS` | Backend | No | `10` |
| `LOG_LEVEL` | Backend | No | `info` |
| `ALLOWED_ORIGINS` | Backend | No | Empty when origins match |

`.env.example` lists names with safe examples. Real `.env` files are ignored by Git. The frontend needs no variables yet, and anything prefixed `VITE_` is public.

## Tests

| Level | Covers |
|---|---|
| Rust unit | Configuration, money, error format |
| Rust integration | Migrations, role privileges, health, status endpoint, real PostgreSQL |
| Frontend unit | Status page states |
| Browser | Success and failure journey, accessibility check, widths 320 and 1280 |
| CI | Deliberate failures block merging |

## Security baseline

Secrets outside Git; scanning in CI; unprivileged database role; security headers; size and time limits; no version or host details from public endpoints; container without root.

## Acceptance criteria

- **P01-A1** A developer follows the README on a clean machine and reaches a working status page.
- **P01-A2** Browser, API and PostgreSQL are connected with real data.
- **P01-A3** Readiness fails when the database is down; liveness does not.
- **P01-A4** The application role cannot change the schema and has no bypass rights.
- **P01-A5** All CI checks run and block on failure.
- **P01-A6** The generated API types match the backend.
- **P01-A7** No floating-point money type exists.
- **P01-A8** Secret and dependency scans have no unresolved critical or high finding.
- **P01-A9** No business feature, paid service or deployment has been added.
- **P01-A10** Documentation matches what was built.

### Added by P002

P002 §25 restates most of the criteria above. These are new:

- **P01-A11** The foundation screen shows the real state of frontend, API and database. It reports an outage of each correctly and recovers. A normal build contains none of this.
- **P01-A12** The brand baseline is applied: palette, Outfit, provisional logo, icons, light, dark and system themes.
- **P01-A13** The foundation screens pass at all nine matrix widths in both themes, with no overflow or clipping.
- **P01-A14** Railway settings, variables, checks and rollback are documented, without any deployment.

## Railway

Phase 01 prepares a container and a [deployment design](../09-infrastructure/RAILWAY_DEPLOYMENT.md). Creating a Railway project costs money and needs separate approval. I recommend an early staging deployment right after Phase 01, so that the response time from Kenya is measured before the scanner design depends on it (D-203, R-004).

## Risks

| Risk | Response |
|---|---|
| New major versions do not work together | Compatibility check in M1; pin older versions if needed |
| Docker remains unavailable | Native PostgreSQL; CI still uses a container |
| Windows path and line-ending problems | Plain folder path; `.gitattributes`; CI on Linux |
| Foundation grows beyond need | Reject anything without a Phase 01 criterion |
