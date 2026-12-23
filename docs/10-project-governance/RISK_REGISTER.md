# Risk register

**Status:** Current on 2026-12-13. Ratings are initial judgements. Review at each phase boundary. Security threats are in [THREAT_MODEL](../06-security-and-compliance/THREAT_MODEL.md).

| ID | Risk | Impact | Likelihood | Response | Trigger to act | Owner | Status |
|---|---|---|---|---|---|---|---|
| R-001 | Funds-flow model turns out to need a licence | High | Medium | Legal advice now; avoid holding money; support two models | Advice received, or provider refuses | Management | Open |
| R-002 | Payment law changes during development | High | Medium | Watch the 2026 Bill; keep providers replaceable | Bill enters Parliament | Management | Open |
| R-003 | Hosting abroad breaches data transfer rules | High | Medium | Counsel before real data; register; contracts | Before first pilot | Management | Open |
| R-004 | Distance to the host makes scanning slow | High | Medium | Measure early in staging; one request per scan | 95th percentile above 1 second | Engineering | Open |
| R-005 | Venue internet fails and gates stop | High | High | Connection test, second network, venue procedure; study offline later | Any pilot | Engineering, organizer | Open |
| R-006 | Scope too large; nothing ships | High | High | Approve the MVP; small milestones; free-event pilot | Phase exceeds its estimate by half | Owner | Open |
| R-007 | Cross-tenant data exposure | High | Medium | Two layers, automated tests, independent review | Any failed isolation test | Engineering | Open |
| R-008 | Payment or ledger error | High | Medium | Exact money, balanced entries, daily reconciliation | Any unexplained difference | Engineering, finance | Open |
| R-009 | Provider approval takes longer than planned | Medium | High | Apply early; do P10 first if blocked | No agreement when P08 starts | Management | Open |
| R-010 | Name already in use or not registrable | Medium | Unknown | Search before branding; identifier is easy to change early | Before public use | Management | Open |
| R-011 | Reliance on one or two people | High | Medium | Documentation, handover, shared access to accounts | Absence | Owner | Open |
| R-012 | Fraudulent organizers sell fake events | High | Medium | Verification, reporting, provider holds, gradual opening | Before open sign-up | Management | Open |
| R-013 | New major library versions do not work together | Low | Low | Checked in P01; TypeScript pinned to 5.9 | Build failure | Engineering | Closed |
| R-014 | Financial plan rests on unexplained revenue | Medium | High | Rebuild the model with cases | Before funding decisions | Management | Open |
| R-015 | Logo arrives late and forces rework | Low | Medium | Approved logo in use since 2026-12-13 (D-017) | – | Owner | Closed |
| R-016 | Documentation drifts from the code | Medium | Medium | Same-change updates; link checks in CI | Any mismatch | Engineering | Open |
| R-018 | The web server's content security policy and the one used in tests are two copies that could drift apart | Medium | Low | CI compares them | Either file changes | Engineering | Open |
| R-017 | Local tools block Phase 01 | Medium | High | Local database no longer needs Docker. Update Node, free disk space | Any build failure | Owner | Open |
| R-019 | A public repository shows the security design, open risks and legal questions | Medium | Medium | Never commit secrets or personal data; secret scan in CI; keep exploitable detail out of documents | Any sensitive finding | Owner | Open |
| R-020 | Every merge to `main` deploys to Railway at once | Medium | Medium | Wait for CI before deploying; serve the tested web image; keep developer pages out of normal builds (`check:developer-text`) | A failed or unexpected deployment | Owner | Open |
| R-021 | Text-message pumping: automated requests for codes run up SMS costs | High | Medium | Limits per number, network and event; a daily platform budget; codes only to opened countries; provider spending caps (D-161) | Daily messages above the budget, or a provider alert | Engineering, owner | Open |
| R-022 | A reassigned mobile number reveals another person's booking | High | Medium | Access per active event only; past orders need their own link (D-240) | Any report of a wrong booking | Engineering | Open |
| R-023 | Cleanup deletes an identity another event still needs, or keeps one it should delete | High | Low | One transaction with row locks; no foreign keys from business records; P006 §56 tests in P06 (D-166) | Any test failure or support case | Engineering | Open |
| R-024 | Phase 05 is large and depends on all of Phase 04 | Medium | High | Eight milestones; P04-M9 reviews the plan first; storage and SMS work last in their groups | A milestone waits on an approval for more than a week | Owner, engineering | Open |
| R-025 | Phase 06 is the largest phase so far and depends on all of Phases 04 and 05 | Medium | High | Eight milestones; P05-M8 reviews the plan first; configuration before behaviour | A milestone waits on an approval for more than a week | Owner, engineering | Open |
| R-026 | A private or unpublished event leaks through a public page, count, address or preview | High | Medium | One public shape built from published rows only; private and missing events answer alike; tests compare them (P06-A9) | Any test failure or report | Engineering | Open |
| R-027 | Rights given for one event open other events or the workspace | High | Low | One function decides rights for an event; tests for every route with a grant on another event (P06-A6) | Any test failure or report | Engineering | Open |
| R-028 | The design editor is a large piece of work, hardest on phones (P008) | Medium | High | Structured document first; milestones that work alone; phone layout designed with the editor | A milestone overruns by half | Engineering | Open |
| R-029 | Exported designs differ from what the editor shows | Medium | Medium | One renderer for both (D-266); picture comparisons in CI; one set of font files | A comparison test fails | Engineering | Open |
| R-030 | A template, font or graphic copies someone else's work or lacks a licence | High | Medium | Original work only (D-258); licence recorded for every asset; mockups never copied | Any asset without a licence record | Owner | Open |
| R-031 | Tickets oversold or issued twice under load | High | Medium | Locked counters and constraints in PostgreSQL; idempotency keys; parallel tests (P009 §88) | Any test or report of a count above capacity | Engineering | Open |
| R-032 | An admission credential leaks through artwork, an export, a log or a message | High | Medium | Credentials only in the issuance service and ticket job; tests search every output for them | Any credential found outside its record | Engineering | Open |
| R-033 | Phase 08 is too large and keeps growing (P009 adds features from P11 and P15) | Medium | High | Nine milestones; owner checkpoint after P08-M6 (D-283); new features only by decision (D-271) | A milestone waits on another for over two weeks | Owner | Open |
| R-034 | Attendee personal data reaches people who should not see it, through registers, imports or exports | High | Medium | Masking by permission; purpose-bound staff access (D-280); audited and escaped exports; minimal forms | Any export or view without the right permission | Engineering | Open |
