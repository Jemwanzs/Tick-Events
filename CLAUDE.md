# Tick'Events: standing development guide

Standing instructions for every Claude Code session. Detail lives in `docs/`; this file says what always applies and where to look.

## Start of every session

1. Read [PROJECT_STATUS](docs/10-project-governance/PROJECT_STATUS.md), [SESSION_HANDOVER](docs/10-project-governance/SESSION_HANDOVER.md) and the open items in the [DECISION_LOG](docs/10-project-governance/DECISION_LOG.md).
2. Read the plan for the current phase and the specifications it touches.
3. Run `git status`. Preserve uncommitted work that you did not create.

## Product

- Official name **Tick'Events**; technical identifier `tickevents`; repository `Tick-Events`. Use the punctuation-free form in code, URLs, packages and database names.
- Owner: SyncScore Limited. Slogan: "Create. Connect. Experience." Brand promise: "Making Every Event Count."
- "EventAxis" in early mockups is a superseded working name. Never use it.

## Fixed technology

React, Vite, TypeScript, Rust, PostgreSQL, Git and GitHub, Railway. Do not substitute any of them without the product owner's explicit approval. Supporting libraries follow the [dependency policy](docs/07-development/DEPENDENCY_POLICY.md); those marked Proposed in [TECHNOLOGY_STACK](docs/04-architecture/TECHNOLOGY_STACK.md) are not approved yet.

## Rules that always apply

**Tenancy and security**
- Every tenant-owned table has `tenant_id` and is isolated in the database as well as the backend. Frontend filtering is never isolation. See [MULTI_TENANCY](docs/04-architecture/MULTI_TENANCY.md).
- Authorize every request in the backend and deny by default. Every new tenant-scoped endpoint ships with a cross-tenant negative test.
- Never log or commit secrets, tokens, payment credentials or attendee personal data. Admission QR codes contain no personal data.

**Money**
- Store integer minor units with an ISO 4217 currency code. No binary floating point.
- Orders, payments, tickets, attendees and admissions are separate records.
- A payment succeeds only when the backend has verified it with the provider. A browser redirect or screenshot proves nothing.
- Pricing and fee figures in the docs are planning assumptions. Never hardcode them.

**Admission**
- Online validation is one atomic database transaction.
- Offline scanning is not approved. Never claim that disconnected scanners prevent duplicates across devices.

**Attendees** (P006)
- Attendees have no permanent account. They prove a mobile number per event, as [ATTENDEE_IDENTITY](docs/05-functional-modules/ATTENDEE_IDENTITY.md) defines. No other module adds its own attendee sign-in.
- A mobile number is never an admission credential, never unique across events, tickets or bookings, and never opens another event or past orders by itself.

**Events** (P007)
- Event states change only through the lifecycle actions, never by sending a status. Completing an event is the only trigger for attendee cleanup, and it touches that event alone. See the [Phase 06 plan](docs/07-development/PHASE_06_PLAN.md).
- Public answers carry published details only. A private or unpublished event answers like a missing one.

**Designs** (P008)
- A design reads event facts from the event record and never changes the event. The backend validates every design document. Only the registration QR goes into promotional work; admission credentials never enter a design, template, export or share link. Nothing is published or sent automatically. See the [Phase 07 plan](docs/07-development/PHASE_07_PLAN.md).

**Tickets** (P009)
- Stock changes only in one database transaction that cannot go below zero. A retried request never reserves or issues again. One service issues tickets, and only when every eligibility condition holds; paid tickets wait for verified payment. Credentials are random, contain no personal data, and never appear in logs, exports or messages. See the [Phase 08 plan](docs/07-development/PHASE_08_PLAN.md).

**Interface**
- Build from 320px upwards. Verify at the widths in the [responsive test matrix](docs/08-quality-assurance/RESPONSIVE_TEST_MATRIX.md), in light and dark modes.
- Target WCAG 2.2 AA. Take colours from [design tokens](docs/03-brand-and-design/DESIGN_TOKENS.md), never hardcoded hex values.
- Default font is Outfit. The approved logo is the "TE" monogram in `assets/brand/logo/` (D-017). Use it through the `Logo` component, on dark surfaces only. Never redraw or recolour it. The checkmark identity is retired. Interface colours are moving to the logo's palette (D-024, values proposed in D-125).

**Global readiness**
- Never hardcode Kenya, KES, +254 or East Africa Time. Store UTC instants and the event's IANA timezone. User-facing text goes through i18n.

## Workflow

Follow [DEVELOPMENT_WORKFLOW](docs/07-development/DEVELOPMENT_WORKFLOW.md): review scope, inspect, plan, implement in small increments, test, update docs, review the diff, commit, report.

- Nothing is complete until it meets the [DEFINITION_OF_DONE](docs/07-development/DEFINITION_OF_DONE.md). Rendering correctly is not done.
- Fix problems at the root cause. Leave no temporary workarounds, duplicate logic or dead code behind.
- Use the status words in [PROJECT_STATUS](docs/10-project-governance/PROJECT_STATUS.md) exactly. Implemented, Verified and Released mean different things.
- Report failed tests, skipped checks and known gaps plainly.
- Update affected docs in the same change. End meaningful sessions by updating PROJECT_STATUS and SESSION_HANDOVER.
- When a business rule is missing, record it in the DECISION_LOG and ask. Do not invent it.

## Ask before

- Starting a new phase.
- Pushing to the remote, unless the owner has approved that push or a standing push policy.
- Deploying, provisioning anything on Railway, or activating any paid service. Merging to `main` deploys the web service on Railway (D-024), and only the owner merges.
- Adding a core technology, or a dependency that the policy says needs approval.
- Force-pushing, rewriting shared history, deleting branches or discarding changes.
- Destructive migrations, or any change to money, admission or tenant isolation semantics.

## Never

- Disable a security control, validation or failing test to get a green build.
- Leave mock data, simulated integrations or dead controls in a production path without a visible label and approval.
- Mix unrelated features in one change, or rewrite working code without a stated reason.

## Commands

Setup is in [README.md](README.md#run-it-locally).

```sh
npm run db:start && npm run db:migrate   # project database, port 5433
npm run dev:api                          # port 8080
npm run dev:worker                       # background jobs; email goes to .local/mail
npm run dev:web                          # port 5173
npm run lint && npm test                 # frontend
npm run test:backend                     # Rust, needs the database
npm run test:e2e                         # browser, needs the database
npm run api:generate                     # after any API change; commit the result
npm run brand:images                     # after changing a logo master; commit the result
npm run check:docs && npm run check:licenses
npm run build && npm run check:size        # first-load JavaScript budget
npm run check:developer-text               # after a normal build: no developer text
```

In `backend/`: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings`. After changing a checked SQL query, set `DATABASE_URL` and run `cargo sqlx prepare --workspace`, then commit `.sqlx/`. Never edit a merged migration.
