# Phase 03 completion report

**Status:** Submitted for approval 2026-12-24, in the order of P004 §47. Not yet approved. The plan is [PHASE_03_PLAN](PHASE_03_PLAN.md).

## A. Summary

Phase 03 gives Tick'Events its foundation of identity, workspaces and security. People can create an account, confirm their address, sign in with a password and an authenticator app, and see and end their sessions. They can create workspaces, invite others, give roles and single rights, hand over ownership, and archive or close a workspace. The database itself keeps workspaces apart, and tests prove it at every change.

All eleven milestones are built and merged (pull requests #20 to #41). P03-M8, this report, is the last.

**The phase is not marked complete.** Two things remain:

1. **P03-A8, the isolation review:** the [pack](../08-quality-assurance/TENANT_ISOLATION_REVIEW.md) is ready, in pull request #42, and waits for your sign-off as reviewer (D-033).
2. **Your approval** of this report.

Nothing here is a business feature: no event, ticket, payment or scan exists (P004 §44). Nothing of it is on the live site. The account and workspace pages are absent from the normal build until the API is hosted (P03-A6), and the API, worker and database run only on a developer's computer, in CI and in a private `staging` copy (GAP-050).

### Acceptance criteria

| Criterion | Result | Evidence |
|---|---|---|
| P03-A1 TEN-1 to TEN-7 pass; REG-02 permanent | Pass | `tenancy.rs`, `workspaces.rs`, `database.rs`; section E |
| P03-A2 S-1, S-2, S-5, S-6 and S-9 pass | Pass | Named tests in section I |
| P03-A3 SEC-001 to SEC-007 met and traced | Pass | [Traceability](../10-project-governance/REQUIREMENTS_TRACEABILITY.md); staff two-step sign-in enforced since P03-M10 |
| P03-A4 Every journey at 320px and by keyboard | Pass, with GAP-032 | Browser journeys at 320 and 1280px in Chromium, Firefox and WebKit, both themes; keyboard walks in `reach.spec.ts` and the journeys. No real phone, screen reader or Safari (GAP-032) |
| P03-A5 Nothing reveals whether an address has an account | Pass | `accounts.rs`, `nothing_shows_whether_an_address_has_an_account` |
| P03-A6 The normal build shows no sign-in | Pass | `check:developer-text`; a browser test opens each address in the normal build |
| P03-A7 First-load JavaScript within 150 KB | Pass | 123.2 KB (`check:size`) |
| P03-A8 Independent review of isolation | **Waiting for your sign-off** | [TENANT_ISOLATION_REVIEW](../08-quality-assurance/TENANT_ISOLATION_REVIEW.md), pull request #42. Two findings, both closed. An outside specialist before real customer data (GAP-033) |
| P03-A9 Invitations: right person, once, in time, sender still allowed | Pass | `people.rs` |
| P03-A10 No granting above one's own, no change to protected roles, last owner stays | Pass | `workspaces.rs`, `governance.rs`, `people.rs` |
| P03-A11 Platform rights only from a separate assignment | Pass | `staff.rs` |
| P03-A12 Profile, password, address, sessions, devices, activity | Pass | `devices.rs`, `second_step.rs`, `security.spec.ts`, `account.spec.ts` |
| P03-A13 Every P004 §41 scenario tested, or a reason recorded | Pass, one partly | Section I: 61 of 62 tested; injection protection is covered by design and partial tests |
| P03-A14 This report covers P004 §47 A to N | Pass | This document |

## B. Identity architecture

- **One identity per person:** `users` holds the name, address, confirmed time, state, language and time zone. A person belongs to any number of workspaces through memberships; no role sits on the user record (P004).
- **Lifecycle:** registered → address confirmed → active; an account can be disabled. Unconfirmed accounts cannot sign in or join a workspace. They are kept for now (GAP-038).
- **Authentication:** email and password, then an authenticator code when turned on (RFC 6238), or a recovery code. Sessions are kept on the server; the browser holds only a random value in a `Secure`, `HttpOnly`, `SameSite` cookie (D-111). Nothing long-lived is in browser storage.
- **Credentials:** Argon2id hashes with settings that are upgraded at the next sign-in; a list of common breached passwords kept on our server (D-129); from 15 to 128 characters, longer ones refused rather than cut, paste allowed (D-136). Authenticator secrets are encrypted with a key outside the database; recovery codes, links and sessions are stored only as hashes.
- **Attendees** are not users and are not part of this phase (P006, ATTENDEE_IDENTITY).

## C. Database architecture

- **Migrations:** 0002 to 0011 in this phase (0001 was Phase 01), each applied once and repeatable in tests; none was edited after merging.
- **Tables (24 new):** `tenants`, `memberships`, `membership_roles`, `membership_permissions`, `roles`, `role_permissions`, `audit_events`, `account_events`, `rate_limits`, `jobs`, `users`, `user_passwords`, `sessions`, `email_tokens`, `user_factors`, `recovery_codes`, `email_changes`, `devices`, `invitations`, `invitation_roles`, `invitation_links`, `ownership_offers`, `staff_roles`, `platform_events`, with `system_info` from Phase 01.
- **Constraints:** every link between workspace records includes `tenant_id` in its foreign key, so it cannot join two workspaces (TEN-5). Workspace states and their moves are enforced by a trigger (D-142, D-170). The database refuses an unknown permission name. Staff and workspaces are kept apart by foreign keys, and staff two-step sign-in by a constraint.
- **Indexes:** 22, for sign-in lookups, registers and paging, and the job queue.
- **Isolation:** shared tables with `tenant_id`, forced row-level security and 53 policies; the application logs in without any right to bypass them (D-103, [ADR 0005](../adr/0005-tenant-isolation.md)). The sixteen tables outside workspace isolation are listed with reasons, and TEN-1 fails the build if another appears.

## D. Authentication and account security

| Area | What works |
|---|---|
| Registration | First name, optional last and display name, address, password. The same answer whether or not the address is in use; the owner of an existing account is told by email |
| Verification | A link that works once, for a limited time, together with the password. A new one can be requested |
| Sign-in | One answer for every refusal; an unconfirmed address is offered the link again; "stay signed in" is off by default (D-143) |
| Password recovery | A link by email; a new password ends every other session; two-step sign-in still applies; it does not sign the person in |
| Two-step sign-in | Authenticator app with a QR code drawn in the page, ten single-use recovery codes, moving to a new phone (D-175), turning off after confirming identity |
| Sessions | Ended after 12 hours unused and 7 days at most (D-130); staff sessions end with the browser (D-173); listed by browser, renamed and ended one by one or all at once |
| Devices | Recognized by their own random cookie; the first sign-in from a new one is emailed (D-144) |
| Account | Profile, password and address changes; recent security activity with refused attempts (D-145); identity confirmed again before sensitive changes (D-156) |

Emails go to a local folder in development and tests. No real email has been sent: that needs a domain and a Resend account (DEP-009).

## E. Multi-tenancy

- **Tenant model:** a workspace has a name and one of seven states (D-142). New workspaces are drafts; staff will open them (P04, P05).
- **Memberships:** active, suspended or ended. Suspending keeps roles; removing takes them away. When a membership ends, the workspace keeps the name and address as they were (GAP-047).
- **Switching:** the address names the workspace and the server keeps no current workspace, so each request and each browser tab stands alone. Everything the page keeps carries the ids of the person and the workspace, and is dropped when either changes.
- **Controls:** a membership check on every request inside a workspace, and row-level security in the database, each tested alone. Another workspace's records answer "not found".
- **Results:** TEN-1 to TEN-7 pass on real PostgreSQL. Someone outside a workspace gets "not found" at all 27 endpoints inside one; someone in another workspace gets "not found" for each of the 11 that name a record. The browser journeys show nothing of one workspace in another, in one tab or several (REG-41).

## F. Roles and permissions

- **Roles:** the default roles of D-028 and D-139 (owner, administrator and the others in [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md)), and custom roles a workspace defines (D-138). A role or a single right can be given with an end time.
- **Permissions:** 12 workspace permissions, each checked by code today. Future ones stay unlisted until what they protect exists. One staff permission, for the platform's history.
- **Enforcement:** every route declares its permission or is listed as public, and a test fails otherwise (S-2). The menus follow what the API reports, but the API decides every request.
- **Delegation:** nobody gives or takes more than they hold; default roles cannot be changed; a custom role is changed only by someone holding all it allows; nobody acts on an owner, only an owner on an administrator (D-168); the last owner cannot leave, and ownership moves only by offer and acceptance (D-169).

## G. Platform administration

- **First owner:** a command on the server appoints the first platform owner from a confirmed account that belongs to no workspace (D-174). There is no public registration of staff and no default password.
- **Boundary:** staff roles live in their own table, separate from workspaces by foreign keys (D-140). Staff routes answer "not found" to everyone else, including workspace owners.
- **Two-step sign-in:** required for staff by a database constraint; staff without it reach nothing.
- **Still to come in Phase 04:** the console, staff register, invitations and roles, approvals, and everything in the [Phase 04 plan](PHASE_04_PLAN.md). With one owner, losing both phone and recovery codes would lock the platform (GAP-048).

## H. Security and privacy

- **Threat model:** [THREAT_MODEL](../06-security-and-compliance/THREAT_MODEL.md), T-01 (tenant leak), T-06 (account takeover), T-07 and T-08 (privilege), T-09 (data in logs) for this phase.
- **Controls:** those in the plan's [table](PHASE_03_PLAN.md#security-controls), each with its test: isolation, route permissions, limits that slow guessing without locking the owner out, equal answers, hashed and encrypted secrets, fresh sessions at sign-in, origin checks against forged requests, and log types that cannot print secrets.
- **Abuse prevention:** limits per account and per address on sign-in, codes, recovery, verification and invitations (D-134, D-167), safe under parallel requests; addresses are stored only as keyed hashes.
- **Audit trail:** `audit_events` per workspace and `account_events` per person; the application can add records, never change or delete them (S-6). They name who, what, whom and when, without passwords, tokens, codes or secrets. The owner of the database could still change them, so they are not claimed immutable.
- **Privacy:** no personal data in logs (S-9); emailed secrets leave the browser address as soon as the page opens; searches for people stay out of the address.
- **Known limitations:** no outside review or penetration test yet (GAP-033, P13); the proxy's visitor address is unconfirmed (GAP-036); no undo for a changed address (GAP-043); no place shown for sessions (GAP-037); no emergency access for a single owner (GAP-048).

## I. Quality assurance

### Commands executed

| Command | Result |
|---|---|
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `npm run test:backend` (all Rust tests on real PostgreSQL) | Pass: 182 tests, of which 126 integration tests on real PostgreSQL, 0 failed |
| `npm run lint`, `npm test` | Lint passes. Unit tests: 236 passed on the second and third runs. The first run had 3 failures, all timeouts of 10 to 14 seconds on pages that did not change, while the computer was busy; they passed alone and in two full runs |
| `npm run build`, `check:size`, `check:developer-text` | Pass; 123.2 KB of 150 KB |
| `npm run check:docs`, `check:licenses` | Pass: 861 links in 108 documents; 344 package licences accepted |
| `npm run test:e2e`, all three browsers | In CI, in Chromium, Firefox and WebKit: passed on #42 (the code of this phase without this report) and on this report's pull request. On this computer only the changed journey (4 of 4) and the screenshot run (2 of 2), because full local runs time out for lack of memory |

### P004 §41 scenarios

| Group | Scenarios | Tests |
|---|---|---|
| Authentication | Registration; duplicate; invalid email and password; verification; expired and reused links; sign-in; wrong sign-in; unconfirmed account; sign-out; recovery; expired and reused recovery links; sessions ended by recovery | `accounts.rs`: `an_account_works_once_its_address_is_confirmed`, `nothing_shows_whether_an_address_has_an_account`, `input_is_checked_and_never_repeated`, `links_work_once_for_their_own_purpose_and_in_time`, `recovery_changes_the_password_and_ends_every_session`, `a_sign_in_cannot_outlive_a_reset_it_overlaps` |
| Two-step sign-in | Setup and a wrong confirmation; right and wrong codes; replay; recovery codes and their reuse; turning off; required for staff | `second_step.rs`: `an_unfinished_setup_changes_nothing`, `signing_in_takes_both_steps`, `a_code_works_once_even_at_the_same_moment`, `sensitive_changes_ask_who_you_are`; `staff.rs`: `staff_never_go_without_a_second_step` |
| Sessions | Expiry; rotation; ending; several at once; ended session refused; disabled account refused | `accounts.rs`: `sessions_expire`, `signing_in_always_gives_a_new_session`, `s_5_ended_sessions_fail_on_the_next_request` (includes a disabled account); `devices.rs`: `signing_out_everywhere_includes_here` |
| Tenant isolation | Read, change, delete; assigning another's roles; another's audit; changed ids; switching; parallel requests; direct requests | `tenancy.rs`: TEN-1 to TEN-6; `workspaces.rs`: `s_1_every_workspace_endpoint_refuses_everyone_else`, `ten_2_records_of_another_workspace_do_not_exist_here`; `audit.rs`: `records_stay_with_their_workspace_and_person`; `workspaces.spec.ts` for switching |
| Authorization | Granting above one's own; escalation; protected roles; last owner; suspended and ended memberships; workspace admin at staff routes; registration never makes staff | `workspaces.rs`: `nobody_gives_or_takes_more_than_they_hold`, `the_default_roles_allow_what_the_matrix_says`; `people.rs`: `anyone_may_leave_except_the_last_owner`, `suspending_pauses_and_removing_ends_a_membership`; `governance.rs`: `an_owner_always_remains`; `staff.rs`: `nobody_else_learns_that_staff_routes_exist`, `the_application_cannot_appoint_or_forge` |
| Invitations | Existing and new people; expired, withdrawn and reused; wrong address; duplicates | `people.rs`: `a_new_person_joins_with_the_offered_roles`, `a_link_works_once_in_time_and_until_it_is_withdrawn`, `nobody_else_can_use_an_invitation`, `one_address_is_invited_once_and_members_are_not` |
| Abuse prevention | Limits on sign-in, recovery, verification and invitations; account discovery; forged requests; unsafe redirects | `accounts.rs`: `guessing_gets_slower_without_locking_the_owner_out`, `nobody_can_be_flooded_with_email`, `only_our_own_pages_may_make_changes`; `limits.rs`; `people.rs`: `invitations_are_limited`; `account.test.tsx`: "leads only to pages of this app" |
| Abuse prevention: injection | Injection | **Partly:** every query is a checked, parameterized SQLx query, so no text from a request becomes SQL; `input_is_checked_and_never_repeated` refuses control characters and over-long values. No dedicated injection test runs a list of attack strings; the penetration test in P13 covers it |

### Not executed

- A screen reader, a real phone and real Safari (GAP-032).
- Real email delivery (DEP-009) and the hosted API in `production` (GAP-050).
- An outside review and penetration test (GAP-033, P13).

### Responsive checks

Every journey runs at 320 and 1280px, in light and dark, with automated accessibility, fit and touch-target checks; the layouts pass the full [matrix](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md) in `reach.spec.ts`. Taking the screenshots found one layout fault: the list of browsers on the security page was narrower than the cards above it. It is fixed in this change, with a test in the [regression register](../08-quality-assurance/REGRESSION_TEST_REGISTER.md#from-defects).

### Known defect

BUG-003: in the WebKit test browser on Windows, changing an address twice failed to resend after the password question. It has not appeared in CI's WebKit on Linux. It stays open.

## J. Screenshots

Taken 2026-12-24 by `tests/e2e/evidence/phase-03.spec.ts`, in Chromium, with invented people and times in UTC; in [evidence/phase-03](../08-quality-assurance/evidence/phase-03/README.md). The screens that show an authenticator key, its QR code or recovery codes are never taken. Phones are 390px wide in light mode; desktops are 1280px in dark mode.

| View | Phone, light | Desktop, dark |
|---|---|---|
| Registration | [Phone](../08-quality-assurance/evidence/phase-03/registration-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/registration-desktop-dark.jpg) |
| Sign-in | [Phone](../08-quality-assurance/evidence/phase-03/sign-in-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/sign-in-desktop-dark.jpg) |
| Email verification: message sent | [Phone](../08-quality-assurance/evidence/phase-03/verification-sent-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/verification-sent-desktop-dark.jpg) |
| Email verification: the link | [Phone](../08-quality-assurance/evidence/phase-03/verification-link-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/verification-link-desktop-dark.jpg) |
| Password recovery | [Phone](../08-quality-assurance/evidence/phase-03/password-recovery-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/password-recovery-desktop-dark.jpg) |
| Account security, with sessions in two browsers | [Phone](../08-quality-assurance/evidence/phase-03/account-security-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/account-security-desktop-dark.jpg) |
| Two-step sign-in: start | [Phone](../08-quality-assurance/evidence/phase-03/two-step-start-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/two-step-start-desktop-dark.jpg) |
| Two-step sign-in: on | [Phone](../08-quality-assurance/evidence/phase-03/two-step-on-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/two-step-on-desktop-dark.jpg) |
| Workspace switcher | [Phone](../08-quality-assurance/evidence/phase-03/workspace-switcher-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/workspace-switcher-desktop-dark.jpg) |
| User register | [Phone](../08-quality-assurance/evidence/phase-03/people-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/people-desktop-dark.jpg) |
| Roles | [Phone](../08-quality-assurance/evidence/phase-03/roles-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/roles-desktop-dark.jpg) |
| A role and its permissions | [Phone](../08-quality-assurance/evidence/phase-03/role-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/role-desktop-dark.jpg) |
| A member's roles and permissions | [Phone](../08-quality-assurance/evidence/phase-03/member-access-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/member-access-desktop-dark.jpg) |
| Workspace security | [Phone](../08-quality-assurance/evidence/phase-03/workspace-security-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/workspace-security-desktop-dark.jpg) |
| History | [Phone](../08-quality-assurance/evidence/phase-03/history-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/history-desktop-dark.jpg) |
| Settings | [Phone](../08-quality-assurance/evidence/phase-03/settings-mobile-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-03/settings-desktop-dark.jpg) |

## K. Documentation

- **Created:** this report, [TENANT_ISOLATION_REVIEW](../08-quality-assurance/TENANT_ISOLATION_REVIEW.md), ADRs 0005 to 0007, the [prompt texts](../10-project-governance/prompts/) P004 to P007, and the plans for Phases 04 to 06.
- **Updated through the phase:** PHASE_03_PLAN, MULTI_TENANCY, SECURITY_ARCHITECTURE, ROLES_AND_PERMISSIONS, DATABASE_ARCHITECTURE, API references, SECURITY_TEST_PLAN, the regression and bug registers, CHANGELOG, PROJECT_STATUS and SESSION_HANDOVER.
- **Decisions:** D-027 to D-033 recorded; D-129 to D-145 and D-155 to D-177 proposed and decided as listed in the [decision log](../10-project-governance/DECISION_LOG.md). D-155 and D-236 are still open.
- **Traceability:** [REQUIREMENTS_TRACEABILITY](../10-project-governance/REQUIREMENTS_TRACEABILITY.md) and the [P004 section map](../10-project-governance/PROMPT_REGISTER.md#p004-section-map).

## L. Git and release

- **Pull requests:** #20 to #23, #26, #27, #29 to #34, #36, #37, #39 to #41 merged into `main` for this phase, with #24, #25, #28, #35 and #38 for its documents. #42 (isolation review) and this report's pull request are open.
- **Pushed:** every branch, under the standing push policy (D-020). Only you merge.
- **Deployed:** merging deploys the web service, which shows the under-development page; no sign-in page is in it. The API and database run in a private `staging` copy only (D-177). Nothing is in `production` beyond the web page.

## M. Outstanding

| Item | Kind | Needed by |
|---|---|---|
| Your sign-off of the isolation review (D-033) | Approval | This phase |
| Outside isolation review (GAP-033) and penetration test (P13) | Security | Before real customer data |
| Screen reader, real phone, real Safari (GAP-032) | Testing | First pilot |
| BUG-003, WebKit on Windows | Defect | Open |
| Domain and Resend account (DEP-009); bounces (GAP-035) | External provider | Before real email |
| API, worker and database in `production` (GAP-050); staging banner and access (GAP-051) | Configuration | Before anyone outside uses an account |
| Visitor address behind Railway's proxy (GAP-036) | Security | Before the API is public |
| Terms and privacy notice (GAP-040) | Legal | Before public registration |
| Unconfirmed accounts, unused invitations and former members kept for ever (GAP-038, GAP-047) | Privacy | With retention periods (D-215) |
| No undo for a changed address (GAP-043); no place for sessions (GAP-037) | Deferred | Support process; location service |
| One platform owner, no emergency access (GAP-048) | Risk | Phase 04 |
| D-155 (appointing above one's own staff rights), D-236 | Decisions | Phase 04 |

## N. Phase 04 plan

The [Phase 04 plan](PHASE_04_PLAN.md) is approved (D-032). As it asks, it was checked against what Phase 03 delivered:

| The plan needs | Delivered |
|---|---|
| Staff roles, required two-step sign-in, first owner, confirming identity again | Yes: P03-M6 and M10 |
| Workspace states, a permission on every route, invitations | Yes: P03-M5 and M9 |
| API and database on Railway | A private `staging` copy only (D-177); `production` needs your approval |
| Domain and Resend account | Not yet (DEP-009) |

Two notes for its first milestones, with no change to its scope:

- Opening a draft workspace is done today only by the test database's owner, in tests. P04-M3 gives staff a narrow, audited database path for it (rule 5), and the application still gets no general right.
- P04-M1 starts with a review of Phase 03. This report and the isolation review are its starting point.

Phase 04 starts only after you approve this report.
