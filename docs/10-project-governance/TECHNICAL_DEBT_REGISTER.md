# Technical debt register

**Status:** Current on 2026-12-13.

Debt is a shortcut taken knowingly, with a plan to remove it. It is not a place for defects, missing requirements or unapproved work.

| ID | Phase | Shortcut | Why accepted | Risk while it stays | Remove by | Approved by | Status |
|---|---|---|---|---|---|---|---|
| TD-001 | P01 | The logo, browser icon and app icons are a provisional drawing of the supplied concept | P002 §13 asks for brand integration, and no production artwork exists (GAP-001) | It could be mistaken for approved artwork | P02, when artwork arrives | P002 §13 permits provisional assets | Open |

Phase 01 deliberately has one small stylesheet and one message file. P02 replaces both, so they are not recorded as debt.

## Rules

- Use `TD-001` onwards. Reference the ID in the code.
- Debt in tenant isolation, authentication, money or admission is not accepted.
- Every item has a removal phase. If it moves twice, the product owner decides again.
- Mock data, simulated integrations and placeholders always appear here.
- Review at every phase completion.
