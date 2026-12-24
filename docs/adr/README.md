# Architecture decision records

An ADR keeps the context and consequences of a significant technical decision. The [decision log](../10-project-governance/DECISION_LOG.md) holds the status of every decision; an ADR adds detail for those that are costly to reverse.

## Process

1. The recommendation enters the decision log as Proposed.
2. Once approved, copy [ADR_TEMPLATE](ADR_TEMPLATE.md) to `NNNN-short-title.md` and record it.
3. Accepted ADRs are not rewritten. A new ADR replaces an old one, and both link to each other.

## Records

| ADR | Subject | Decision | Status |
|---|---|---|---|
| [0001](0001-modular-monolith-with-axum.md) | Modular monolith with Axum | D-101 | Accepted |
| [0002](0002-sqlx-and-forward-only-migrations.md) | SQLx and migrations | D-102 | Accepted |
| [0003](0003-repository-and-frontend-layout.md) | Repository and frontend layout | D-104, D-105, D-106, D-115 | Accepted |
| [0004](0004-frontend-libraries.md) | Frontend libraries for the design system | D-110, D-021 | Accepted |
| [0005](0005-tenant-isolation.md) | Tenant isolation | D-103 | Accepted |
| [0006](0006-server-side-sessions.md) | Sessions | D-111, D-130 | Accepted |
| [0007](0007-background-jobs-in-postgresql.md) | Background jobs and outbox | D-112 | Accepted |
| [0008](0008-approvals-by-a-second-person.md) | Approvals by a second person | D-147, D-148 | Accepted |
| [0009](0009-one-access-check.md) | One access check | D-150 | Accepted |
| [0010](0010-console-data-paths.md) | Console data paths | D-188 | Accepted |

## Queue

| Planned | Subject | Decision | Write when |
|---|---|---|---|
| – | Web server and single address | D-118 | Before first staging |
| 0011 | Public page rendering | D-120 | Before P07 |
| 0012 | Admission credentials | D-114 | Before P08 |
| 0013 | Ledger and funds flow | D-201 | Before P09 |
