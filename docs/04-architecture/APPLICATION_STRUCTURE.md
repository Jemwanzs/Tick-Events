# Application structure

**Status:** Approved (D-104, D-105). Phase 01 created everything except the parts marked for later.

## Repository layout

```text
Tick-Events/
├── apps/
│   ├── web/                  React app: public, attendee, organizer, console
│   │   └── src/
│   │       ├── app/          Entry, router, providers
│   │       ├── features/     One folder per product feature
│   │       ├── shared/       API client, i18n, money, time, UI
│   │       └── styles/       Tokens and global styles
│   └── scanner/              Scanner PWA (added in Phase 10)
├── backend/
│   ├── Cargo.toml            Workspace
│   ├── database/             Login and database setup for a new server
│   ├── .sqlx/                Committed query checks
│   ├── openapi.json          Generated API contract
│   ├── crates/
│   │   ├── server/           Binary: `api`, `migrate`, `openapi`; `worker` from P03
│   │   ├── core/             Money, time and identifiers
│   │   └── <module>/         identity, tenancy, events… (added by phase)
│   └── migrations/
├── packages/                 Shared frontend code, when a second app needs it
├── scripts/                  Development and checking commands
├── tests/e2e/                Playwright
├── docs/  assets/
├── .github/workflows/
├── compose.yaml              Local PostgreSQL
└── package.json              npm workspaces
```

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

Phase 01 has only `server` and `core`; configuration, database access and error handling live in `server` until a second crate needs them. Add a crate when its module starts.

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
