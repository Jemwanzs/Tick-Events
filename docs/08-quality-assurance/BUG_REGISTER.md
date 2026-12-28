# Bug register

**Status:** Current on 2026-12-28. BUG-003 and BUG-004 are open; BUG-005 is fixed. Documentation gaps belong in the [gap register](../10-project-governance/GAP_REGISTER.md).

| ID | Found | Phase | Summary | Severity | Status | Owner | Fixed in | Regression test |
|---|---|---|---|---|---|---|---|---|
| BUG-001 | 2026-12-13 | P01 | `npm run db:start` never returns on Windows when its output is piped, because the database server keeps the stream open | Low; developers only | Verified | Engineering | 8516500 | None automated. Checked by hand through a pipe |
| BUG-002 | 2026-12-20 | P03 | Roles given to someone at once could be listed in a different order than they were given, because ids made in the same millisecond were in random order. One test therefore failed now and then, and stopped the CI run of pull request #32 on `main` | Low; no effect on rights | Fixed | Engineering | Pull request of P006A | `ids_created_at_the_same_instant_keep_their_order` in `core/src/id.rs` |
| BUG-003 | 2026-12-20 | P03 | In the WebKit test browser on Windows, a change of email address was twice not sent again after the password question. The browser said "Send failed since rewinding of the data stream failed"; the page said the service could not be reached and kept what was typed. Seen twice in 7 runs of a test that intercepted the first request, at 320px in light mode. Not seen in 48 runs of that step alone, 24 intercepted and 24 not, nor in about 620 requests to a small server. **Cause unknown** | Low; the person can send again | Open | Engineering | | `security.spec.ts` now gets the refusal from the API, without intercepting. Watch for the message, and check on a real Safari (GAP-032) |
| BUG-004 | 2026-12-28 | P04 | On the development machine (Windows), `npm test` fails the same 5 to 8 frontend tests in every full run: the first test of `account`, `staff-invitations`, `workspace`, `passkeys` and `security` waits for a lazily loaded page, which is still "Loading…" after its wait runs out. Each file passes alone, 3 workers fail one test, and the unchanged commit 9fa100a fails the same way, so the cause is load, not a change. CI passes | Low; tests only | Open | Engineering | | Make those tests wait for the page as long as loading can take under load, rather than the default |
| BUG-005 | 2026-12-28 | P04 | In the console, adding a currency or language, or enabling or disabling a currency, said it was done when the API had refused a field (such as a code already in the register): the refusal showed in the form, and a success message appeared as well. `useChange` announced success whatever the request answered | Low; nothing was changed | Fixed | Engineering | P04-M4 part 2 | `revokes at once, and says why when there is nothing to revoke` in `console/integrations.test.tsx` |

## Recording a bug

Use `BUG-001` onwards and never reuse a number. Include steps, expected and actual result, environment, commit, and impact on money, admission or privacy. Severity follows [QA_STRATEGY](QA_STRATEGY.md#defects). Do not paste personal data or secrets.

Statuses: Open, In progress, Fixed, Verified, Deferred (needs approval and a reason), Not a bug.

Security bugs are reported through [SECURITY.md](../../SECURITY.md). Record only a neutral summary here until they are fixed.

If GitHub Issues becomes the working tool, this file will link to it, so there are never two lists.
