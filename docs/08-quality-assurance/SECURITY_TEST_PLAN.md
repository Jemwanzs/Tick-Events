# Security test plan

**Status:** Proposed. The Phase 01 baseline (headers, limits, database login, supply chain), tenant isolation in the database, the audit trail, limits, accounts, sessions, permissions and two-step sign-in are tested. Controls are in [SECURITY_ARCHITECTURE](../06-security-and-compliance/SECURITY_ARCHITECTURE.md).

## Automated, every change

| Test | Threats | From |
|---|---|---|
| Secret scan over history | T-18 | P01 |
| Dependency vulnerability and licence scan | T-18 | P01 |
| Security header check | T-09 | P01 |
| Database role privileges | T-01 | P01 |
| Tenant table audit (TEN-1) | T-01 | P03 |
| Cross-tenant read, write and delete for each endpoint | T-01 | P03 |
| Every route has a permission or is declared public | T-07 | P03 |
| Sessions, recovery, account discovery, forged requests (`accounts.rs`) | T-06 | P03 |
| Second step: every way around it, reuse, guessing, confirming identity (`second_step.rs`) | T-06 | P03 |
| Role matrix, including refusals | T-07, T-08 | P03 |
| Log content patterns | T-09 | P03 |
| Upload rejection samples | T-10 | P05 |
| Callback forgery and replay | T-04, T-05 | P09 |
| Concurrent admission | T-03 | P10 |

## P004 scenarios

Where each group of P004 §41 is tested. P03-M8 checked them one by one (P03-A13): each scenario and its test are in the [Phase 03 report](../07-development/PHASE_03_REPORT.md#p004-41-scenarios).

| Group | Milestone | State |
|---|---|---|
| Authentication, 15 scenarios | P03-M4 | Active (`accounts.rs`) |
| Sessions, 6 | P03-M4; devices and "remember me" in P03-M6 | Active (`accounts.rs`, `devices.rs`) |
| Two-step sign-in, 9 | P03-M6; staff in P03-M10 | Active (`second_step.rs`, `staff.rs`) |
| Tenant isolation, 9 | P03-M1 in the database; P03-M5 for requests; P03-M11 for the browser | Active (`tenancy.rs`, `workspaces.rs`, `workspaces.spec.ts`) |
| Authorization, 8 | P03-M5, P03-M9, P03-M10 | Active for roles, rights, ownership and the last owner (`workspaces.rs`, `people.rs`, `governance.rs`) and for staff (`staff.rs`) |
| Invitations, 7 | P03-M9 | Active (`people.rs`) |
| Abuse prevention, 8 | P03-M4; invitations in P03-M9; redirects in P03-M7 | Active (`accounts.rs`, `limits.rs`, `people.rs`, `account.test.tsx`), except a dedicated injection test: queries are parameterized and input is checked; P13's penetration test covers the rest |

## Manual, by phase

| Phase | Focus |
|---|---|
| P03 | Session fixation, recovery abuse, account discovery, multi-factor bypass; independent review of isolation |
| P04 | Reaching the console from tenant accounts; staff access controls |
| P07 | Stored scripts in event content; private event discovery |
| P08 | Guessing passes and links; stock hoarding |
| P09 | Price changes in requests; refund races; payout diversion |
| P10 | Stolen device, manual code guessing, changed gate or event |

## External, before launch

An independent penetration test in P13, covering all experiences, with a retest of fixes. The host's acceptable use rules must be checked first. Only test Tick'Events systems, never a payment provider's.

Reference: OWASP Application Security Verification Standard, level 2 (Proposed), with the OWASP Top 10 as a minimum check.

## Rules

Test only in development and staging, with generated data. Record findings privately, with severity and an owner. A critical finding stops the milestone. Publishing exploit detail in shared channels is not allowed.

## Findings

| ID | Date | Finding | Severity | Status |
|---|---|---|---|---|
| F-1 | 2026-12-23 | Two endpoints that name a record had no test from another workspace (isolation review) | Low: test gap, no leak | Closed |
