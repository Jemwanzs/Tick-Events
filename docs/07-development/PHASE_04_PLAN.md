# Phase 04 plan: platform owner console, global administration and SaaS governance

**Status:** Approved 2026-12-17 (D-032); started 2026-12-24 after the Phase 03 report was approved (D-035). P04-M1, P04-M2, X1 and X2 merged; the owner added X1 and X2 (D-040). P04-M3 parts 1 to 3 merged (#55 to #57); part 4 implemented. Requested by Development Prompt 005 (P005, [full text](../10-project-governance/prompts/P005.md), D-031). Work starts when Phase 03 is complete and its report is approved, as P005 §2 and P004 §48 require. P03-M8 checks this plan against what Phase 03 really delivered before work begins. Every section of P005 is mapped in the [prompt register](../10-project-governance/PROMPT_REGISTER.md#p005-section-map).

## Objective

SyncScore can run Tick'Events from one secure console: customers, staff, markets, plans, features, support, notices and security. Every later module reads its settings from here, so none needs its own copy.

## Scope

**In:** the tenant register and Organizer 360, workspace states and controlled creation, the register of people, staff management, approvals by a second person, markets, currencies, languages, platform settings, the integration registry, plans with versions, entitlements, feature flags, subscription and discount records, the verification queue, legal document versions, support cases, announcements and banners, template versions, dashboard, security centre, system health and audit search.

**Out:**

| Left out | Belongs to |
|---|---|
| Public onboarding, sending verification documents, file uploads | P05 |
| Event register and event moderation | P06 |
| Calculating fees on real orders, ledger, invoices, settlement, provider connections | P09 |
| Charging subscriptions, automatic renewal or restriction for non-payment | P12 |
| SMS, WhatsApp, push, campaigns | P11 |
| Signing in as a customer | Not planned (P005 §12, §28) |
| Incident and monitoring suites | Not claimed. P13 chooses monitoring |

A module that waits for a later phase has no menu item in the normal build. A figure whose source does not exist says "Not available yet", never zero.

## What it needs first

| Needed | From | Without it |
|---|---|---|
| Staff roles, required two-step sign-in, first owner, confirming identity again | P03-M6, M10 | Nothing here can start |
| Workspace states, permissions on every route, invitations | P03-M5, M9 | No tenant register or staff invitations |
| D-146 to D-154, D-217 and D-227 | Approved (D-032) | – |
| API and database on Railway, at least a staging copy | Owner: cost, region (D-203), D-107, D-119 | Everything is built and tested, but SyncScore cannot use the console |
| A domain and a Resend account | Owner (DEP-009) | No email to customers; notices show inside the product only |
| A second person at SyncScore with approval rights | Not planned: the owner approves alone (D-032) | The waiting period of D-148 applies |

## Phase 03 checked against this plan (P04-M1)

What Phase 03 really delivered, checked in the code on 2026-12-24 against what this plan expects. No milestone has to change. Three things limit who can use the console, and none of them blocks building it.

| This plan expects | Phase 03 delivered | Effect here |
|---|---|---|
| Staff roles, required two-step sign-in, a first owner | Eight roles in `staff_roles` (D-140, D-146). The database keeps no staff account without two-step sign-in and a confirmed address. The first owner is appointed by a command on the server. Staff sessions end after 30 minutes unused and 12 hours at most | M2 invites the others through the console (part 2b-1) and changes roles, suspends, restores and signs staff out (part 2b-2) |
| Confirming identity again | Each session records when its person last confirmed it. Sensitive workspace actions ask again after 15 minutes | Sensitive console actions use the same check |
| Staff kept apart from workspaces | A staff account can never hold a membership, in the database. Staff routes answer like a missing address to everyone else, and roles are read in the transaction that does the work | The boundary for P04-A1 exists. M1 adds the console screens on top |
| Platform history | `platform_events`, readable by the owner, security administrator and auditor (D-176). The application login may only read it | M2 lets the application add console records, never change them |
| Workspace states, permissions on every route, invitations | The seven states (D-142), `tenant.*` permissions checked on every route, invitations by email (P03-M5, M9, M11) | The tenant register (M3) reads these tables through named functions (ADR 0010) |
| The console frame | The P02 frame has a console variant, shown only in developer builds with the menu of P003 §14 | M1 makes it real, with the groups of P005 §4 (D-152) |
| API and database on Railway | A private `staging` copy since 2026-12-20 (D-177), with no public address | **Limit:** SyncScore can try the console only once staging has an address that staff can reach (D-153) |
| Email | Sent by the worker through Resend once a domain exists. Locally it goes to `.local/mail` | **Limit:** the notice to every owner in the single-approver wait (D-148) reaches nobody until DEP-009 and GAP-050 are done |
| Independent checks | Isolation reviewed by the owner (D-034) | **Limit:** GAP-032 (manual device checks) and GAP-033 (outside specialist) stay open |

Recorded with this check: the console's [threat model](../06-security-and-compliance/THREAT_MODEL.md#platform-owner-console-p04-m1), [ADR 0008](../adr/0008-approvals-by-a-second-person.md) (approvals), [ADR 0009](../adr/0009-one-access-check.md) (the access check), [ADR 0010](../adr/0010-console-data-paths.md) (console data paths, D-188) and the [permission map](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md#platform-permissions-d-287) (D-287, approved D-036).

## Design rules

1. **One source for each fact.** The console reads the same tables as the workspace. Totals are counted, not typed in.
2. **One way to decide access.** A central check answers "may this person use this feature here?". Modules ask it and never compare plans themselves.
3. **Published settings do not change.** Plans, legal documents and templates get a new version. What a customer agreed to stays readable.
4. **Sensitive actions are requests.** They carry a reason, are approved by someone else, are checked again when carried out, and run once.
5. **The console has its own database paths.** Each read or change across workspaces is a narrow, named and audited function. There is no general way round tenant isolation (P004 §8).
6. **No extra infrastructure.** PostgreSQL holds the queue and outbox (D-112); one backend, no separate services.

### Who may use a feature (D-150)

All of these must say yes, checked in this order. The first "no" is the answer, and the reason is recorded.

| # | Question | Source |
|---|---|---|
| 1 | Is the person signed in, with the second step where required? | Sessions |
| 2 | Is the workspace in a state that allows it? | Workspace state and security restriction |
| 3 | Is the country open for it? | Market |
| 4 | Is the feature switched on? | Flag |
| 5 | Does the plan include it, within its limits? | Entitlement |
| 6 | Does the person's role allow it, for this event or gate? | Permission |

A flag can switch a feature off or limit who sees it. It can never grant a permission or skip a security control. Where several flag rules fit, "off for everyone" wins; then the rule for the workspace, the plan, the country and the general setting, in that order. Two rules for the same target are refused when saved. An unknown flag is off.

### Approvals (D-147, D-148)

| State | Moves to |
|---|---|
| Pending | Approved, rejected, returned, cancelled, expired |
| Returned | Pending, cancelled |
| Approved | Carried out, failed, expired |
| Rejected, cancelled, expired, carried out, failed | None; start a new request |

Needs a second person: changing a platform owner or high-privilege role, suspending or closing a workspace, commercial overrides above a set limit (no limit is set, so every discount needs one, D-324), publishing prices, opening a market, changing integration credentials, broad announcements, and loosening a security rule.

**At once, reviewed afterwards:** stopping an account, a session or a workspace to contain an attack. The review is recorded within the period set in settings.

## Money rules

- Prices are whole minor units with a currency. Percentages are whole basis points: 2.5% is 250 (D-149). No floating point.
- A currency's decimal places come from the ISO 4217 table already in `money.rs`: KES 2, UGX 0.
- The calculator takes the rounding rule as an input and has no hidden default. Until the accountant decides (D-219), it serves previews and tests only.
- Order of calculation, proposed for tests: base price, then one discount of the highest priority, then fees. Discounts do not add up unless both say so. A result below zero is refused, not set to zero.
- The example plans of P005 §15 are test data for development. They are never seeded elsewhere or shown to customers (D-202).

## Data

P005 §39 lists possible tables and asks to reuse what exists.

| P005 | Here | Isolation |
|---|---|---|
| Tenant, user, role, session, audit | Existing tables | Unchanged |
| `platform_settings` | `platform_settings`: typed keys, checked in code, with history | Platform |
| `market_configurations`, `currency_configurations`, `language_configurations` | `markets`, `market_currencies`, `market_languages`. Codes and decimal places stay in code; the tables hold our choices | Platform |
| `commercial_plans`, `_versions`, `plan_entitlements` | `plans`, `plan_versions`, `plan_prices`, `plan_entitlements` | Platform |
| `tenant_subscriptions` | Same name | `tenant_id`, forced policies |
| `commercial_adjustments` | Same name, plus `workspace_commercial_adjustments` for a discount for one workspace (D-324) | Register: platform, since a discount can be for a plan or a country. Workspace table: `tenant_id`, forced policies |
| `feature_flags`, `_assignments` | `feature_flags`, `feature_flag_rules` | Platform |
| `integration_registry`, `_configurations` | `integrations`, `integration_configurations`. Secrets are encrypted in a separate table that no list reads | Platform; organizers' own arrive in P09 with `tenant_id` |
| `organizer_verification_*` | `verification_cases`, `verification_requirements` | Cases: `tenant_id` |
| `support_cases`, `_messages`, `_notes`, `_events` | Same names. Internal notes are in their own table, so no customer query can return one | The person who opened the case (D-329): a case may name a workspace, but the workspace grants nothing |
| `platform_announcements` | `announcements`, for notices and banners | Platform; only the person's own matches are returned |
| `notification_templates` | `templates`, `template_versions` | Platform |
| `legal_documents`, `_versions` | Same names, plus `legal_acceptances` | Acceptances: own rows |
| `administrative_approval_requests`, `_actions` | `approval_requests`, `approval_actions`. Workspaces use the same engine later (D-029) | Platform rows and `tenant_id` rows kept apart |
| `security_incidents` | Same name | Platform |

## Milestones

P005 §43 in the order its parts depend on each other. Approvals and settings move forward, because suspension, pricing and markets use them. Larger milestones may take more than one pull request.

| ID | Content | P005 | Done when |
|---|---|---|---|
| P04-M1 | Review of Phase 03; administrative threat model; ADRs for approvals, access checks and console data paths; `platform.*` permissions; the real console shell with the new menu | 04.1; §4, §5, §41 | A tenant owner gets 404 everywhere; each staff role sees only its own items |
| P04-M2 | Approvals; platform settings with history; staff register, invitations, roles, access history | §13, §36, §37 | Every approval test of §44 passes, including a double click and a lost right. Part 1 (approval engine, settings) implemented; part 2a (staff register and access history, read only) implemented; part 2b-1 (invitations, D-192, D-193, D-195) implemented; part 2b-2 (role changes, suspension, ending sessions, D-193, D-194, D-196) implemented |
| P04-X1 | Added by the owner (D-040): passwords from 8 characters with two-step sign-in for every account before it uses a workspace (D-288) | P004 §12, §17 | Implemented: a workspace refuses anyone without it, a short or common password is refused, and existing accounts keep theirs |
| P04-X2 | Added by the owner (D-040): passkeys, unlocked by the device's PIN, fingerprint or face (D-289). After P04-M2, with `webauthn-rs` (D-041) | P004 §17 | Signing in with a passkey works on a phone and a computer; a passkey from another site or device is refused; attempts are limited. Implemented: backend tests with a software authenticator and a browser test with Chromium's virtual one cover signing in, refusal and limits. A real phone and computer are a manual check (GAP-032) |
| P04-M3 | Tenant register, Organizer 360, states, controlled creation; register of people, restriction, ending sessions | 04.2; §7 to §10, §12 | Failed creation leaves nothing behind; suspension stops the next request; personal data is masked and each reveal is audited. Built in four parts (D-198). Part 1 merged (#55): the register and Organizer 360, masked, with each reveal of an owner's address recorded by the database. Part 2 merged (#56): suspending a workspace, for security at once or for administrative reasons with a second person, and lifting it, through one database function that records the change, tells the workspace and emails its owners (D-199). Restriction comes with P05 and P12 (D-290). Part 3 merged (#57): staff set up a draft workspace whose owner arrives only by invitation, through one database function, so a failure leaves nothing behind and a retry makes nothing twice (D-291). Part 4 implemented: the register of people, masked, with each reveal recorded; restricting, restoring and signing out an account that is not staff, at once, apart from its workspace memberships, through one database function that records the change, tells the person in their activity and emails them (D-292). Exports of personal data wait for D-293. M3 is complete once part 4 is reviewed and merged |
| P04-M4 | Markets, currencies, languages, integration registry with protected secrets | 04.3; §21 to §25 | No country is open by default; no answer ever contains a secret. Part 1 (markets, currencies, languages; D-294, migration 0021) merged as #59 (D-294 approved, D-049). Part 2 (integration registry with sealed credentials; D-296, migration 0022) merged as #61 (D-296 approved, D-050), completing M4; health checks and the states that need them come with each adapter (P09, P11) |
| P04-M5 | Plans, versions, prices, calculator, entitlements, flags, subscriptions, discounts | 04.4; §14 to §20 | Generated money cases pass in 0, 2 and 3 decimal currencies; a published version cannot change; nothing charges. Built in four parts: plans, versions, prices and entitlements; subscriptions with the entitlement evaluation service; feature flags in the order of D-150; discounts and the calculator. Part 1 (D-304, migration 0023) merged as #62. Part 2 (D-305 and D-306, migration 0024, crate `tickevents-entitlements`) merged as #63. Part 3 (D-321 and D-322, migration 0025, crate `tickevents-features`) merged as #65. Part 4 in two pull requests: 4a, the calculator and the kinds of money (D-323), merged as #66 into the flags branch and carried to `main` by #67; 4b, the discount register with approval (D-324, approved D-055, migration 0026), merged as #68 into the calculator branch and carried to `main` by its own pull request, completing M5. Promotion codes for tickets follow in P11, and the most-uses figure is used up once orders and invoices exist |
| P04-M6 | Verification queue; legal documents with versions and acceptance | 04.5; §11, §32 | Every decision has a reason; only a reviewed document can be published. Built in three parts: legal documents with versions, review and publishing by a second person; acceptance, with registration and a prompt for the version in force; the verification queue with organizer types and requirement rules (D-164). Part 1 (D-325, approved D-056, migration 0027) merged as #70. Part 2 (D-326, approved D-057, migration 0028, crate `tickevents-legal`) implemented: public pages for published versions, acceptance on registration and when a version comes into force, evidence in the console. Part 3 is built in two: 3a, organizer types and verification requirements configured in the console (D-327, migration 0029), implemented; 3b, verification cases per workspace with the queue, decisions, reasons and evidence (D-328, migration 0030), implemented |
| P04-M7 | Support cases; announcements and banners; template versions | 04.6; §27 to §31 | A customer never receives an internal note; a banner reaches only its audience and ends on time. Built in three parts: support cases; announcements and banners; template versions. Part 1 (D-329, migration 0031, crate `tickevents-support`) implemented: a person opens and follows their own cases from their account, staff work them from the console queue with replies, internal notes, assignment, priority, resolution and closing, and the person is told by email without the words |
| P04-M8 | Dashboard, security centre, system health, audit search | 04.7; §6, §33 to §35 | Each figure has a source and a definition; no green state without a check behind it |
| P04-M9 | Integration, security and regression tests, screenshots, report, Phase 05 plan | 04.8; §44, §45, §50 | Findings closed or recorded; work stops for approval |

Each milestone brings its own screens, tested at 320, 768 and 1280px, in both themes and by keyboard. Registers become cards on a phone, with the P02 components.

## Acceptance criteria

- **P04-A1** No console route answers anyone without an active staff role, two-step sign-in and the permission it declares. Tenant owners get 404.
- **P04-A2** Nobody approves their own request. An approved request runs once, and only if it is still allowed.
- **P04-A3** The last platform owner cannot be removed, and no staff member can raise their own rights.
- **P04-A4** A workspace is created completely or not at all. Its owner arrives by invitation or with a confirmed account, never with a shared password.
- **P04-A5** Suspending and restoring take effect at the next request, in the API as well as on screen.
- **P04-A6** Personal data is masked by default. Seeing it needs a permission and a reason, and leaves a record.
- **P04-A7** A published plan, legal document or template cannot change. Earlier versions stay readable.
- **P04-A8** The access check gives the same answer for the same facts, and no flag can grant what a permission refuses.
- **P04-A9** Money tests pass without floating point, and nothing can charge anyone.
- **P04-A10** A market, plan or integration is off until it is deliberately opened.
- **P04-A11** Support cases, notes and notices never reach another workspace.
- **P04-A12** Every sensitive action has an audit record with actor, target, reason, result and request number, without secrets.
- **P04-A13** Figures without a source are marked unavailable.
- **P04-A14** Every scenario in P005 §44 has an automated test, or a recorded reason why not.
- **P04-A15** Every check of Phases 01 to 03 still passes, and first-load JavaScript for visitors stays within 150 KB.
- **P04-A16** The report covers P005 §50, parts A to O.

## Risks

| Risk | Response |
|---|---|
| The console becomes a way round tenant isolation | Rule 5; the isolation suite also runs against console paths; independent review |
| Much configuration before any event exists, so some choices prove wrong | Build what the next phases read, keep versions, and change by a new version |
| Only one person can approve, and losing their access would stop administration | D-148; recovery codes kept safely; a second owner can be added at any time |
| Suspension harms ticket holders | D-227; no link between subscription state and admission |
| The phase is large | Nine milestones, each useful and reviewable alone |
| Legal texts and prices arrive late | The tools work with drafts; publishing waits for approval |
