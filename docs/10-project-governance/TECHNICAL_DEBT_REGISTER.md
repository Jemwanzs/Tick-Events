# Technical debt register

**Status:** Current on 2026-12-13.

Debt is a shortcut taken knowingly, with a plan to remove it. It is not a place for defects, missing requirements or unapproved work.

| ID | Phase | Shortcut | Why accepted | Risk while it stays | Remove by | Approved by | Status |
|---|---|---|---|---|---|---|---|
| TD-001 | P01 | A provisional drawing of the ticket logo was used for part of one day | No logo had been chosen | – | Removed 2026-12-13 with D-017 | P002 §13 | Closed |

Phase 01 deliberately has one small stylesheet and one message file. P02 replaces both, so they are not recorded as debt.

## Rules

- Use `TD-001` onwards. Reference the ID in the code.
- Debt in tenant isolation, authentication, money or admission is not accepted.
- Every item has a removal phase. If it moves twice, the product owner decides again.
- Mock data, simulated integrations and placeholders always appear here.
- Review at every phase completion.
