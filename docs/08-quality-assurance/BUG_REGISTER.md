# Bug register

**Status:** Current on 2026-12-20. No defect is open. Documentation gaps belong in the [gap register](../10-project-governance/GAP_REGISTER.md).

| ID | Found | Phase | Summary | Severity | Status | Owner | Fixed in | Regression test |
|---|---|---|---|---|---|---|---|---|
| BUG-001 | 2026-12-13 | P01 | `npm run db:start` never returns on Windows when its output is piped, because the database server keeps the stream open | Low; developers only | Verified | Engineering | 8516500 | None automated. Checked by hand through a pipe |
| BUG-002 | 2026-12-20 | P03 | Roles given to someone at once could be listed in a different order than they were given, because ids made in the same millisecond were in random order. One test therefore failed now and then, and stopped the CI run of pull request #32 on `main` | Low; no effect on rights | Fixed | Engineering | Pull request of P006A | `ids_created_at_the_same_instant_keep_their_order` in `core/src/id.rs` |

## Recording a bug

Use `BUG-001` onwards and never reuse a number. Include steps, expected and actual result, environment, commit, and impact on money, admission or privacy. Severity follows [QA_STRATEGY](QA_STRATEGY.md#defects). Do not paste personal data or secrets.

Statuses: Open, In progress, Fixed, Verified, Deferred (needs approval and a reason), Not a bug.

Security bugs are reported through [SECURITY.md](../../SECURITY.md). Record only a neutral summary here until they are fixed.

If GitHub Issues becomes the working tool, this file will link to it, so there are never two lists.
