# Project status

**Updated:** 2026-12-30

| Item | State |
|---|---|
| Current phase | P04 Platform owner console, global administration and SaaS governance |
| Phase status | P01: complete and approved (D-018). P02: approved with the manual device and screen reader checks open ([report](../07-development/PHASE_02_REPORT.md), D-027, GAP-032). P03: complete and approved (D-035), with GAP-032 and GAP-033 open ([report](../07-development/PHASE_03_REPORT.md)). P04: started 2026-12-24 |
| Last completed milestone | P03-M11, the workspace screens: workspaces, people and invitations (#37), roles, member access and ownership (#40), and security, history and settings (#41), merged by 2026-12-23. Like the account screens, left out of the live site until the API is hosted (P03-A6) |
| Current milestone | P04-M5 is complete in code: plans (#62), subscriptions (#63), feature flags (#65), the calculator (#66, carried to `main` by #67) and the discount register with approval (D-324, approved D-055, migration 0026; #68, which landed in the calculator branch and was carried to `main` by #69). P04-M6 (P005 §11, §32) is built in three parts within the approved plan: part 1, legal documents with versions, a recorded review and publishing by a second person (D-325, approved D-056, migration 0027), merged as #70; part 2, acceptance (D-326, approved D-057, migration 0028), merged as #71; part 3a, organizer types and verification requirements in the console (D-327, approved D-058, migration 0029), and part 3b, verification cases and the queue (D-328, approved D-059, migration 0030), merged as #72, so P04-M6 is complete in code. P04-M7 (P005 §27 to §31) is built in three parts: part 1, support cases (D-329, approved D-060, migration 0031, crate `tickevents-support`), is implemented on `feat/p04-m7-support`; part 2, announcements and banners, and part 3, template versions, follow. Prompt 012 (Phase 11) recorded by #64 |
| Approved scope | [PHASE_04_PLAN](../07-development/PHASE_04_PLAN.md) (D-032); prompts in the [prompt register](PROMPT_REGISTER.md) |
| Deployment | The whole application runs in `production` for testing (D-039, #49): web, API, migrations and PostgreSQL 17 in Amsterdam with daily, weekly and monthly backups, at a Railway-generated address kept out of the repository. No worker yet, so no email (DEP-009, DEP-003). `staging` is unused. `main` deploys after CI passes. [Details](../09-infrastructure/RAILWAY_DEPLOYMENT.md) |
| Remote repository | Public since 2026-12-13 (D-019). `main` requires a pull request and five passing checks (GAP-017 closed) |
| **Next action** | **Merge P04-M7 part 1, support cases (D-329 approved, D-060), once CI passes; migration 0031 runs in production.** Decide with counsel whether an account that has not accepted the version in force is stopped until it does (D-326, open). M7 part 2 (announcements and banners) follows. D-307 to D-320 are to be decided before a Phase 11 plan; D-311 would change the money rule for cash |

## Decisions needed now

1. Before real customer data in `production`, an outside specialist reviews tenant isolation (GAP-033). The Phase 03 report is approved (D-035).
2. Before real email is sent: a domain (DEP-009), verified in your Resend account. Never send the Resend key in chat or commit it.
3. Confirm your GitHub email is private (GAP-023). New commits use your private GitHub address.
4. Supply vector, light and single-colour versions of the logo (GAP-001).
5. Start legal advice on ticket money and data transfer (D-201, D-203), and have terms of service and a privacy notice written (GAP-040).
6. Before P07: which fonts organizers may choose (D-236; a list is proposed in D-259).
7. Development Prompt 006 is recorded with a proposed [Phase 05 plan](../07-development/PHASE_05_PLAN.md). To decide before Phase 05 starts: when attendee access and cleanup are built (D-158, recommended in P06), the attendee identity model, phone library, code figures, storage, onboarding, organizer types and address (D-159 to D-165), and the product questions D-237 to D-243. Paid services to choose: file storage (D-237) and an SMS provider (D-238). Legal review of attendee data retention (GAP-046).

8. Development Prompt 007 is recorded with a proposed [Phase 06 plan](../07-development/PHASE_06_PLAN.md), to start after Phase 05. To decide before then: the event record and lifecycle (D-178 to D-187) and the product questions D-244 to D-255, chiefly whether the public event page and registration QR move from P07 into P06 (D-244), and what attendees must be told on postponement or cancellation (GAP-052).

9. Development Prompt 008 is recorded with a proposed [Phase 07 plan](../07-development/PHASE_07_PLAN.md), to start after Phase 06. To decide before then: chiefly whether a structured design editor replaces the approved choices-only model of D-128 (D-256), and the renderer (D-266, a spike in P07-M1); also D-257 to D-269. Missing: original template artwork or a designer (GAP-053), rendering libraries and fonts to evaluate (GAP-054, GAP-055).

10. Development Prompt 009 is recorded with a proposed [Phase 08 plan](../07-development/PHASE_08_PLAN.md), to start after Phase 07. To decide before then: attendee identity per event rather than per number (D-270, needed before P05-M7), bringing transfers, promotion codes, approvals, invitations and waitlists into P08 (D-271), the 10-minute hold and late-payment rule (D-272), and D-273 to D-286. Missing: tax guidance for ticket orders (GAP-056), an XLSX library (GAP-057), printers and phones for pass tests (GAP-059).

11. Development Prompt 010 (Phase 09, payments) is recorded with its [section map](PROMPT_REGISTER.md#p010-section-map) and four concept images, to be planned after Phase 08. To decide before its plan: the collection model and accounting treatment (D-295), and who holds ticket money (D-201, legal advice).

12. Development Prompt 011 (Phase 10, access control) is recorded with its [section map](PROMPT_REGISTER.md#p011-section-map) and nine concept images, one of them a preview of P012 (Phase 11). To be planned after Phase 08. To decide before its plan: the manual code format (D-297), bringing zones and sessions into P10 (D-298), corrections instead of overriding "already used" (D-299), offline admission kept off (D-300), how scanner staff sign in (D-301), geofencing (D-302) and live updates (D-303).

13. Development Prompt 012 (Phase 11, event operations) is recorded with its [section map](PROMPT_REGISTER.md#p012-section-map), eleven concept images (one a preview of P013) and an outline in [EVENT_OPERATIONS](../05-functional-modules/EVENT_OPERATIONS.md). To be planned after Phases 08 to 10. To decide before its plan: scope and MVP boundary (D-307), workforce identity (D-308), compensation in P12 (D-309), walk-in registration (D-310), cash at the desk, which changes the money rule (D-311), readiness (D-312), closure (D-313), drafts on the device (D-314), feedback after cleanup (D-315), files (D-316), announcements (D-317), partners (D-318), budgets (D-319) and permissions (D-320). Missing: a malware scanning service (GAP-062).

Everything else is in the [decision log](DECISION_LOG.md).

## What works, and where

Asked for in P006A §10. "Tested" means in CI and on a developer's computer. The API and database also run in the private `staging` environment. Nothing here is Released: no customer can reach any of it.

| Subject | Prompt | Built | Tested | In `production` |
|---|---|---|---|---|
| Web app, API and database together | P002 | Yes | Yes | Web app only |
| Responsive design system | P003 | Yes | Yes, except screen reader, real phones and real Safari (GAP-032) | Public page only |
| Accounts and sign-in | P004 | API and screens | Yes. No real email has been sent | No |
| Isolation between workspaces | P004 | Yes, in the database and the API | Yes. The independent review is open (GAP-033) | No |
| Roles and permissions | P004 | API and screens (P03-M11 part 2) | Yes | No |
| Platform owner | P004 | Staff accounts and their separation, in the API | Yes | No |
| Platform owner console | P005 | The frame, home page and audit log, with a menu built from each person's platform permissions (P04-M1). Approvals and platform settings with history (P04-M2 part 1). The staff register and access history (part 2a). Staff invitations (part 2b-1). Changing roles, suspending, restoring and signing staff out (part 2b-2). The tenant register and Organizer 360, suspending a workspace and setting one up (P04-M3 parts 1 to 3). The register of people, with restricting, restoring and signing out an account (part 4). Countries and markets, currencies and languages (P04-M4 part 1). The integration registry with sealed credentials (part 2). Plans with versions, prices and entitlements (P04-M5 part 1). Subscriptions and the entitlement service (part 2). Feature flags (part 3). Quotes from the one calculator (part 4a). The discount register with approval (part 4b). The other areas follow in P04-M6 to M8 | Yes, in CI and in Chromium locally | No |
| Organizer onboarding | P006 | Documented. Plan proposed; not built | – | No |
| Temporary attendee identity | P006 | Documented. Plan proposed; not built | – | No |
| Stored data | P002 | PostgreSQL, 11 migrations | Yes, also after restarts | No |
| Modules working together | P001 | Accounts, workspaces, roles, history, jobs and email | Yes. Events, tickets and payments do not exist yet (P06 to P09) | No |

## Phase 01 acceptance

| Criterion | Result | Evidence |
|---|---|---|
| P01-A1 README leads to a working status page | Pass, with a limit | Followed in a fresh clone on 2026-12-12, on the same computer. Not repeated since |
| P01-A2 Browser, API and PostgreSQL connected | Pass | Browser test reads a value that exists only in the database |
| P01-A3 Readiness fails without the database; liveness does not | Pass | Rust tests, and a browser test that cuts the real connection and restores it |
| P01-A4 Application login cannot change the schema or bypass rules | Pass | Nine forbidden statements refused; privileged logins refused at startup |
| P01-A5 All CI checks run and block on failure | Pass | All five jobs pass on `main`, and since 2026-12-13 they are required before a merge |
| P01-A6 Generated API types match the backend | Pass | Regenerated without differences |
| P01-A7 No floating-point money | Pass | Generated tests; lint rule forbids floating-point arithmetic |
| P01-A8 No critical or high finding | Pass | cargo-deny, npm audit and gitleaks are clean |
| P01-A9 No business feature, paid service or deployment | Pass | Reviewed |
| P01-A10 Documentation matches what was built | Pass | Updated on this branch |
| P01-A11 Screen shows the real connection state | Pass | Both kinds of outage and recovery tested against real services; a normal build has no such code |
| P01-A12 Brand baseline applied | Pass | Approved logo (D-017), palette, Outfit and themes |
| P01-A13 All nine widths, both themes | Pass | [Results log](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md#results-log) |
| P01-A14 Railway preparation documented | Pass | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md). Both images build and run in CI; nothing tried on Railway |

## Testing

Phase 02 results are in its [report](../07-development/PHASE_02_REPORT.md#g-technical-and-regression-checks). The table below is the Phase 01 record.

Run on 2026-12-13 on Windows, with Node.js 24.24.0, Rust 1.96.1 and PostgreSQL 17.5.

| Check | Result |
|---|---|
| Rust tests | 34 passed |
| Frontend tests | 33 passed |
| Browser tests | 84 passed: 28 each in Chromium, Firefox and WebKit |
| Format, lint, types, release-style web build | Pass |
| Secrets, vulnerabilities, licences | Pass |
| Documentation links | All resolve |
| GitHub Actions | All five jobs passed on `main` (run 5, attempt 2). Attempt 1 failed while starting the database container, before any project code ran; cause not seen (GAP-022) |
| Container images | Both built, run without root rights and stopped cleanly in CI |
| Web server configuration (Caddyfile) | Routing, caching, 404 and security headers checked in CI |
| Docker database setup | Works in CI and on the development machine |
| Screen reader, real phones, real Safari | Not done |

## Defects

None open. BUG-001 and BUG-002 were found and fixed. Also fixed before commit: enlarged text widened the page at 320 px.

## Security concerns

- No security contact yet (GAP-013).
- The repository is public (R-019), and the owner's email is in its history (GAP-023).
- Overseas hosting of personal data needs legal advice before any pilot (D-203).

## Dependencies

Most urgent: legal adviser, payment providers, vector logo files. See the [dependency register](DEPENDENCY_REGISTER.md).

## Pending work

Phases 04 to 15, each awaiting its own approval. Plans are written for P04 (approved), P05 to P08 (proposed).

## Phase 00 acceptance

Criteria from P001 §21.

| Criterion | Result | Evidence |
|---|---|---|
| Local directory inspected | Pass | Empty folder, no Git repository |
| Git configuration verified | Pass | `main`; `origin` is the official URL; remote reachable and has no branches |
| Existing work preserved | Pass | None existed locally or remotely |
| Documentation structure established | Pass | [Index](../README.md) |
| Vision and scope documented | Pass | [01-product](../01-product/PRODUCT_VISION.md) |
| Brand guidelines documented | Pass | Logo files still missing (GAP-001) |
| Core stack preserved | Pass | [TECHNOLOGY_STACK](../04-architecture/TECHNOLOGY_STACK.md) |
| Mobile-first standards established | Pass | [RESPONSIVE_DESIGN](../03-brand-and-design/RESPONSIVE_DESIGN.md) |
| Preliminary architecture documented | Pass | [SYSTEM_ARCHITECTURE](../04-architecture/SYSTEM_ARCHITECTURE.md) |
| Security and isolation documented | Pass | [SECURITY_ARCHITECTURE](../06-security-and-compliance/SECURITY_ARCHITECTURE.md), [MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md) |
| Financial integrity documented | Pass | [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md) |
| Roadmap established | Pass | [DEVELOPMENT_ROADMAP](../07-development/DEVELOPMENT_ROADMAP.md) |
| CLAUDE.md created | Pass | [CLAUDE.md](../../CLAUDE.md) |
| Standards and quality gates established | Pass | [DEFINITION_OF_DONE](../07-development/DEFINITION_OF_DONE.md) |
| Decision, risk and gap registers established | Pass | This folder |
| Traceability established | Pass | [REQUIREMENTS_TRACEABILITY](REQUIREMENTS_TRACEABILITY.md) |
| Phase 01 planned | Pass | [PHASE_01_PLAN](../07-development/PHASE_01_PLAN.md) |
| References and links checked | Pass | Scripted check; see below |
| No application functionality built | Pass | No source code files |
| No infrastructure provisioned | Pass | Only Railway's public documentation was read |
| No secrets exposed | Pass | Pattern scan of text files; images reviewed by eye |
| Gaps and decisions reported | Pass | Registers in this folder |

## Status words

| Word | Meaning |
|---|---|
| Proposed | Suggested; nobody has agreed |
| Awaiting approval | Ready for the product owner's decision |
| Approved | Agreed by the product owner |
| Planned | Scheduled in a phase; not started |
| In progress | Being worked on |
| Implemented | Code exists; not yet proven |
| Under testing | Verification is running |
| Verified | Criteria passed, with evidence |
| Blocked | Cannot continue; reason recorded |
| Deferred | Postponed by decision |
| Released | In use in production |

Registers also use **Open** and **Closed** for questions, risks and gaps.
