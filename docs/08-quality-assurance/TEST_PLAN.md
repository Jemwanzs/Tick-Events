# Test plan

**Status:** Proposed. Scenarios are planned, not written or run. Detailed cases are added in the phase that builds each feature.

## Case numbering

`TC-<requirement ID>-<n>`, for example `TC-SEC-014-1`. Acceptance criteria such as ACC-1 stay in their specification, and the test cites them.

## Critical scenarios

| Scenario | Criteria | Phase |
|---|---|---|
| Browser shows live database data; a stopped API shows an error | P01-A2 | P01 |
| A database outage and an API outage are told apart, and the page recovers by itself | P01-A3 | P01 |
| A normal web build contains no connection details | P01-A11 | P01 |
| Application database role cannot alter the schema | P01-A4 | P01 |
| Money calculations stay exact across currencies | FIN-004 | P01 |
| Components at all widths, in both themes, by keyboard | RSP, A11Y | P02 |
| Tenant B cannot reach tenant A by any route | TEN-1 to TEN-7 | P03 |
| Full role and permission matrix, including refusals | S-2 | P03 |
| Reset, session expiry and revocation | S-5 | P03 |
| Platform staff blocked from attendee data without a reason | FR-ADM-002 | P04 |
| New organizer completes setup on a phone | FR-ONB-001 | P05 |
| Two people edit one event | FR-EVT-002 | P06 |
| Event across a daylight saving change | NFR-GLB-002 | P06 |
| Private event does not appear anywhere public | FR-MKT-002 | P07 |
| Last tickets contested by many buyers | TKT-1 | P08 |
| Hold expires during checkout | D-218 | P08 |
| Pass opens on a weak connection and scans from screen and paper | FR-PAS-001, FR-PAS-002 | P08 |
| Forged, altered, late, repeated and missing callbacks | PAY-1 to PAY-5 | P09 |
| Simultaneous and excessive refunds | FIN-D | P09 |
| Daily reconciliation with seeded differences | FIN-007 | P09 |
| Simultaneous scans of one ticket | ACC-1 | P10 |
| Lost response and retry | ACC-2 | P10 |
| Every scan result, with and without sound | ACC-6, ACC-7 | P10 |
| Network loss during a shift | ACC-9 | P10 |
| Message sent only with consent | FR-COM-002 | P11 |
| Reports equal the ledger | FIN-G | P12 |
| Sale peak and gate peak together | NFR-PRF-001 | P13 |
| Restore from backup within target | SEC-016 | P13 |

## Entry and exit

**Start testing** when the specification is approved, the build passes and test data exists.

**Finish a milestone** when all planned cases have run, no critical or high defect is open, the regression suite passes, and results are recorded with the commit, environment and date.

## Evidence

Automated: link to the CI run. Manual: tester, device, browser, date, result and screenshot without personal data. Link both from [REQUIREMENTS_TRACEABILITY](../10-project-governance/REQUIREMENTS_TRACEABILITY.md).
