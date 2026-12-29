# Application structure

**Status:** Approved (D-104, D-105). Phase 01 created everything except the parts marked for later.

## Repository layout

```text
Tick-Events/
├── apps/
│   ├── web/                  React app: public, attendee, organizer, console
│   │   ├── public/           Manifest, generated icons, theme script
│   │   ├── src/
│   │   │   ├── app/          Entry, routes, page frame, error page
│   │   │   ├── features/     One folder per product feature
│   │   │   ├── shared/       API client, text, page parts; shared/ui for components
│   │   │   └── styles/       Design tokens and global styles
│   │   ├── Caddyfile         Production web server
│   │   └── Dockerfile
│   └── scanner/              Scanner PWA (added in Phase 10)
├── backend/
│   ├── Cargo.toml            Workspace
│   ├── database/             Login and database setup for a new server
│   ├── .sqlx/                Committed query checks
│   ├── openapi.json          Generated API contract
│   ├── crates/
│   │   ├── server/           Binary: `api`, `worker`, `migrate`, `openapi`, `email-check`
│   │   ├── core/             Money, the one calculator (D-323), time and identifiers
│   │   ├── accounts/         Registration, sign-in, recovery, sessions
│   │   ├── audit/            Records of who did what
│   │   ├── email/            Sending email, and the provider's adapter
│   │   ├── entitlements/     What a workspace's plan includes: the one service modules ask (D-305)
│   │   ├── features/         Whether a feature is switched on for a workspace: the one flag service (D-150, D-321)
│   │   ├── jobs/             Background job queue
│   │   ├── legal/            Published legal documents and their acceptance by accounts (D-326)
│   │   ├── limits/           Limits on repeated attempts
│   │   ├── tenancy/          Workspace isolation in the database
│   │   ├── staff/            The platform console: staff, approvals, registers, plans, subscriptions, feature flags, discounts, legal documents
│   │   ├── workspaces/       Workspaces, roles, and who may do what
│   │   └── <module>/         events, ticketing… (added by phase)
│   └── migrations/
├── packages/                 Shared frontend code, when a second app needs it
├── scripts/                  Development and checking commands
├── tests/e2e/                Playwright
├── docs/
├── assets/brand/             Master brand files; a script makes the web versions
├── .github/workflows/
├── compose.yaml              Local PostgreSQL
└── package.json              npm workspaces
```

## Compared with the structure proposed in P002 §4

P002 asks for an evaluation and allows existing conventions. The responsibilities are the same; some names differ.

| P002 | Here | Reason |
|---|---|---|
| `frontend/` | `apps/web/` | Approved in D-104. The scanner becomes a second frontend in P10, as `apps/scanner/` |
| `components/`, `layouts/`, `hooks/`, `pages/`, `services/`, `utils/` | `app/`, `features/`, `shared/` | Code that changes together stays together. A folder per kind spreads one feature over six places |
| `backend/src/…` | `backend/crates/server/src/`, `crates/core/` | Separate crates let the compiler enforce module boundaries |
| `domain/`, `modules/`, `services/` | One crate per module, from P03 | Would be empty now |
| `infrastructure/` | `Dockerfile` and `Caddyfile` beside the app they run | Would hold nothing else |
| `frontend/public/brand/` | `assets/brand/logo/`, scaled by `npm run brand:images` | One set of masters, and a documented process for web copies |

Empty folders are not created in advance. `packages/` appears when the scanner needs the design system.

## One web app first

Marketplace, attendee portal, organizer workspace and console share a design system, API client and login. One app with route-level code splitting avoids duplicate code, while each visitor downloads only the area they use. (D-105)

The scanner is separate because it needs its own service worker scope, a very small bundle and a controlled update schedule.

The console ships in the web bundle as separate chunks. The backend, not a hidden interface, protects it. If platform-level network restrictions are wanted later, it can move to its own host name.

## Module shape in the backend

```text
crates/events/src/
├── lib.rs        Public interface used by other modules
├── http.rs       Routes, request and response types
├── service.rs    Business rules and transactions
├── repo.rs       SQL; the only place that touches this module's tables
└── model.rs      Domain types and states
```

So far there are `server`, `core`, `accounts`, `tenancy`, `workspaces`, `audit`, `limits`, `jobs` and `email`. Routes live in `server/src/http/` for now; configuration, database access and error handling live in `server` until a second crate needs them. Add a crate when its module starts.

## Feature shape in the frontend

`features/<name>/` holds its routes, components, queries and tests. A feature imports from `shared/`, not from another feature's internals.

## Naming

| Thing | Style | Example |
|---|---|---|
| Rust crates and modules | snake_case | `ticketing` |
| React components | PascalCase | `TicketCategoryForm` |
| TypeScript files | kebab-case | `ticket-category-form.tsx` |
| Database | snake_case, plural tables | `ticket_categories` |
| JSON fields | camelCase | `startsAt` |
| URL paths | kebab-case, plural | `/ticket-categories` |
| Environment variables | UPPER_SNAKE_CASE | `DATABASE_URL` |
