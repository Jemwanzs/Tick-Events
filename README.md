# Tick'Events

**Create. Connect. Experience.**

Tick'Events is a multi-tenant event management, ticketing and access control platform, developed and owned by SyncScore Limited. Organizers use it to create, brand, publish, sell, run and report on events without developer help. Kenya is the first market; the design is international from the start.

## Status

**Phase 03: authentication, tenancy and security.** The foundation and the design system are done. There are no product features yet. The current position is in [PROJECT_STATUS.md](docs/10-project-governance/PROJECT_STATUS.md).

## Where to start

| You want to | Read |
|---|---|
| Understand the product | [Product vision](docs/01-product/PRODUCT_VISION.md), then [master scope](docs/01-product/MASTER_PRODUCT_SCOPE.md) |
| See what is planned and when | [Development roadmap](docs/07-development/DEVELOPMENT_ROADMAP.md) |
| Understand the architecture | [System architecture](docs/04-architecture/SYSTEM_ARCHITECTURE.md) |
| See what still needs a decision | [Decision log](docs/10-project-governance/DECISION_LOG.md) |
| Contribute | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Report a security issue | [SECURITY.md](SECURITY.md) |
| Browse everything | [Documentation index](docs/README.md) |

## Run it locally

You need [Node.js 24](https://nodejs.org), [Rust through rustup](https://rustup.rs) and either Docker or an installed PostgreSQL 17. On Windows, Rust also needs the Visual Studio C++ build tools.

```sh
npm ci
cp .env.example .env    # PowerShell accepts this too
npm run db:start        # or: docker compose up -d --wait
npm run db:migrate
npm run dev:api         # leave running
npm run dev:web         # in a second terminal
```

Open <http://localhost:5173> (passkeys need a name, not an address). The "Development foundation" panel should show Frontend, Backend and Database as connected. It checks the real services every ten seconds. The first build takes several minutes, because rustup installs the pinned Rust version and all dependencies compile.

Before the first browser test, run `npx playwright install chromium` in `tests/e2e`.

| Command | Does |
|---|---|
| `npm run db:start`, `db:stop`, `db:reset` | Runs the project's own PostgreSQL on port 5433 without Docker. `reset` deletes its data |
| `docker compose up -d --wait` | The same database through Docker. Use one or the other |
| `npm run db:migrate` | Applies migrations |
| `npm run staff:owner -- <address>` | Makes a confirmed account with two-step sign-in the first [platform owner](docs/06-security-and-compliance/SECURITY_ARCHITECTURE.md#platform-staff-p03-m10) |
| `npm run dev:api` | API on port 8080 |
| `npm run dev:worker` | Background jobs. Email is saved to `.local/mail` and not sent |
| `npm run dev:web` | Web app on port 5173; `/gallery` shows tokens and components, `/create-account` starts an account (run the worker too) |
| `npm run test:backend` | Rust tests; needs the database |
| `npm test` | Frontend unit tests |
| `npm run test:e2e` | Browser tests; builds everything and needs the database server. Uses a database of its own. Add `-- account` for one file |
| `npm run lint`, `npm run format` | Checks or fixes style |
| `npm run api:generate` | Regenerates `openapi.json` and the TypeScript types after an API change |
| `npm run brand:images` | Remakes the web logo and icons after a master in `assets/brand/logo` changes |
| `npm run check:docs`, `check:licenses` | Checks links and npm licences |
| `npm run check:size` | After a build: first-load JavaScript within its 150 KB budget |
| `npm run check:developer-text` | After a normal build: no text of the developer pages, or of the account pages while they are left out |

### Stop, restart and fix

Press Ctrl+C in each terminal to stop the API and web app. `npm run db:stop` stops the database and keeps its data. Start again with `db:start`, `dev:api` and `dev:web`.

| Problem | Do this |
|---|---|
| "Backend: Unavailable" | Check the API terminal. Is it running, and on port 8080? |
| "Database: Unavailable" | Run `npm run db:start`, then `npm run db:migrate` |
| The API lists missing settings and stops | Compare your `.env` with `.env.example` |
| The API refuses its database login | `DATABASE_URL` must use `tickevents_app`, not an administrator |
| A port is already in use | Stop the other program. The ports are 5173, 8080 and 5433 |
| PostgreSQL does not start | Read `.local/postgres.log` |
| "PostgreSQL programs not found" | Install PostgreSQL 17, or set `PG_BIN` to its `bin` folder |
| The disk is full | Delete `backend/target`. It rebuilds in a few minutes |

## Core technology

React, Vite and TypeScript on the frontend; Rust on the backend; PostgreSQL for data; GitHub for source control; Railway for hosting. These are fixed. See [TECHNOLOGY_STACK.md](docs/04-architecture/TECHNOLOGY_STACK.md).

## Ownership

Copyright SyncScore Limited. All rights reserved. The repository is publicly visible, but the code is proprietary and no open-source licence is granted. Formal licence wording is awaiting legal review (GAP-014 in the [gap register](docs/10-project-governance/GAP_REGISTER.md)).
