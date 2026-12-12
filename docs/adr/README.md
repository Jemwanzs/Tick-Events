# Architecture decision records

An ADR keeps the context and consequences of a significant technical decision. The [decision log](../10-project-governance/DECISION_LOG.md) holds the status of every decision; an ADR adds detail for those that are costly to reverse.

## Process

1. The recommendation enters the decision log as Proposed.
2. Once approved, copy [ADR_TEMPLATE](ADR_TEMPLATE.md) to `NNNN-short-title.md` and record it.
3. Accepted ADRs are not rewritten. A new ADR replaces an old one, and both link to each other.

## Records

None yet. No architecture recommendation has been approved, so writing accepted records now would be misleading.

## Queue

| Planned | Subject | Decision | Write when |
|---|---|---|---|
| 0001 | Modular monolith with Axum | D-101 | Phase 01 approved |
| 0002 | SQLx and migrations | D-102 | Phase 01 approved |
| 0003 | Repository and frontend layout | D-104, D-105 | Phase 01 approved |
| 0004 | Tenant isolation | D-103 | Before P03 |
| 0005 | Sessions | D-111 | Before P03 |
| 0006 | Background jobs and outbox | D-112 | Before P03 |
| 0007 | Public page rendering | D-120 | Before P07 |
| 0008 | Admission credentials | D-114 | Before P08 |
| 0009 | Ledger and funds flow | D-201 | Before P09 |
