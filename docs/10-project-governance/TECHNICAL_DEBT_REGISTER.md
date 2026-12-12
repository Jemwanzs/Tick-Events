# Technical debt register

**Status:** Current on 2026-12-12.

Debt is a shortcut taken knowingly, with a plan to remove it. It is not a place for defects, missing requirements or unapproved work.

| ID | Phase | Shortcut | Why accepted | Risk while it stays | Remove by | Approved by | Status |
|---|---|---|---|---|---|---|---|
| – | – | None accepted | – | – | – | – | – |

Phase 01 deliberately has browser-default styling and one small message file. Both are in its approved plan and are replaced in P02, so they are not recorded as debt.

## Rules

- Use `TD-001` onwards. Reference the ID in the code.
- Debt in tenant isolation, authentication, money or admission is not accepted.
- Every item has a removal phase. If it moves twice, the product owner decides again.
- Mock data, simulated integrations and placeholders always appear here.
- Review at every phase completion.
