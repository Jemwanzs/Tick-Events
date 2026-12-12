# Tick'Events

**Create. Connect. Experience.**

Tick'Events is a multi-tenant event management, ticketing and access control platform, developed and owned by SyncScore Limited. Organizers use it to create, brand, publish, sell, run and report on events without developer help. Kenya is the first market; the design is international from the start.

## Status

**Phase 01: full-stack foundation.** The repository runs a connected skeleton: web app, API and database. It has no product features yet. The current position is in [PROJECT_STATUS.md](docs/10-project-governance/PROJECT_STATUS.md).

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
cp .env.example .env
npm run db:start        # or: docker compose up -d --wait
npm run db:migrate
npm run dev:api         # leave running
npm run dev:web         # in a second terminal
```

Open <http://127.0.0.1:5173/system-status>. It should say that the API and database are connected. The first build takes several minutes, because rustup installs the pinned Rust version and all dependencies compile.

Before the first browser test, run `npx playwright install chromium` in `tests/e2e`.

| Command | Does |
|---|---|
| `npm run db:start`, `db:stop`, `db:reset` | Runs the project's own PostgreSQL on port 5433 without Docker. `reset` deletes its data |
| `docker compose up -d --wait` | The same database through Docker. Use one or the other |
| `npm run db:migrate` | Applies migrations |
| `npm run dev:api` | API on port 8080 |
| `npm run dev:web` | Web app on port 5173 |
| `npm run test:backend` | Rust tests; needs the database |
| `npm test` | Frontend unit tests |
| `npm run test:e2e` | Browser tests; builds everything and needs the database |
| `npm run lint`, `npm run format` | Checks or fixes style |
| `npm run api:generate` | Regenerates `openapi.json` and the TypeScript types after an API change |
| `npm run check:docs`, `check:licenses` | Checks links and npm licences |

## Core technology

React, Vite and TypeScript on the frontend; Rust on the backend; PostgreSQL for data; GitHub for source control; Railway for hosting. These are fixed. See [TECHNOLOGY_STACK.md](docs/04-architecture/TECHNOLOGY_STACK.md).

## Ownership

Copyright SyncScore Limited. All rights reserved. This is a private, proprietary repository and no open-source licence is granted. Formal licence wording is awaiting legal review (GAP-014 in the [gap register](docs/10-project-governance/GAP_REGISTER.md)).
