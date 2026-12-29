# Development roadmap

**Status:** Phase sequence Approved as the planning baseline (P001 §16). Phase details and adjustments are Proposed. No dates are committed (GAP-011).

## Sequence

| Phase | Prompt | Name | Depends on | Status |
|---|---|---|---|---|
| P00 | 001 | Project planning and initialization | – | Verified; approved 2026-12-12 |
| P01 | 002 | Full-stack foundation | P00 | Verified; approved 2026-12-13 (D-018) |
| P02 | 003 | Brand identity, responsive design system and application experience | P01 | Approved 2026-12-17 with manual checks open ([report](PHASE_02_REPORT.md), D-027) |
| P03 | 004 | Authentication, tenancy and security | P01, P02 | In progress ([plan](PHASE_03_PLAN.md), D-027; extended by P004, D-030; D-136 to D-145 approved) |
| P04 | 005 | Platform owner console, global administration and SaaS governance | P03 | Planned; plan approved ([plan](PHASE_04_PLAN.md), P005, D-032) |
| P05 | 006 | Organizer onboarding, workspace and attendee identity | P03, P04 | Planned; plan proposed ([plan](PHASE_05_PLAN.md), P006) |
| P06 | 007 | Event Book, Event Studio, event lifecycle and publishing | P05 | Planned; plan proposed ([plan](PHASE_06_PLAN.md), P007) |
| P07 | 008 | Event Design Studio, automated branding, promotional assets and templates; discovery | P06 | Planned in the proposed [Phase 07 plan](PHASE_07_PLAN.md) (P008). Name from P007 §70 O (D-244) |
| P08 | 009 | Registration, ticketing and attendee management | P06, P07 | Planned in the proposed [Phase 08 plan](PHASE_08_PLAN.md) (P009) |
| P09 | 010 | Payment integrations and financial integrity | P08, D-201 | Planned. Prompt received 2026-12-28 ([P010](../10-project-governance/prompts/P010.md)); plan to be written |
| P10 | 011 | Access control and scanner | P08 | Planned. Prompt received 2026-12-28 ([P011](../10-project-governance/prompts/P011.md)); plan to be written |
| P11 | 012 | Event operations, workforce, tasks, programmes, incidents and walk-in registration | P06, P08, P09, P10 | Planned. Prompt received 2026-12-29 ([P012](../10-project-governance/prompts/P012.md)); plan to be written |
| P12 | 013 | Analytics, finance and subscriptions | P09 | Planned. Previewed in P012 as analytics, accounting, settlements, subscription management, SaaS billing and revenue intelligence; settled when P013 arrives |
| P13 | 014 | Comprehensive QA, UAT and production readiness | P09, P10, MVP parts of P12 | Planned |
| P14 | 015 | Controlled commercial launch | P13 | Planned |
| P15 | 016 | Post-launch enhancements and global expansion | P14 | Planned |

"Prompt" is the number of the owner's development prompt for that phase. The owner's 16-step journey (IMG-26, 2026-12-17) uses these numbers and matches the phases one for one, so nothing is renumbered. Its step 008 names the Event Design Studio only; public event pages stay in P07 (D-154).

Two earlier plans exist: seven phases over 22 weeks (IMG-12) and a 15-step journey (IMG-20). The journey matches this sequence, with numbers shifted by one. The 22-week plan is superseded as a structure and its duration is not endorsed.

## Recommended sequencing adjustments

Approved as D-116 (D-027). The order of phases stays the same.

| # | Adjustment | Reason |
|---|---|---|
| 1 | Bring basic transactional email and the job worker into P03 | Account verification and password reset need them; P11 is too late |
| 2 | Bring object storage into P05 | Logos are uploaded there; banners follow in P07 |
| 3 | Event Studio steps are added by the phase that owns them | Tickets, payments and gates do not exist in P06 |
| 4 | Event pages ship without purchase buttons, in P06 if D-244 is approved, otherwise in P07 | Avoids dead controls until P08 |
| 5 | Record fees in P09, bill subscriptions in P12 | Past orders must carry correct fees from the first sale |
| 6 | Run a free-event pilot after P08 and P10 | Tests gates before money is involved |
| 7 | Allow P10 before P09 if legal or provider approval is slow | Scanning depends on tickets, not payments |
| 8 | Keep event-day basics in P10 | Gate teams cannot wait for P11 |

Security, accessibility and performance work happens in every phase. P13 confirms it and is not where it begins.

## Common to every phase

**Security:** new tenant endpoints have cross-tenant tests, permissions and audit. **Responsive:** RSP-1 to RSP-10 and the accessibility criteria for every new screen. **Testing:** the levels in [QA_STRATEGY](../08-quality-assurance/QA_STRATEGY.md), plus regression. **Acceptance:** [DEFINITION_OF_DONE](DEFINITION_OF_DONE.md). **Approval:** the product owner approves the plan before work and the completion report after it. **Exclusions:** anything owned by a later phase.

The sections below add what is specific.

## P00 Project planning and initialization

- **Objective:** a reliable documented base. **Scope:** documentation, standards, registers, Phase 01 plan. **Exclusions:** application code, infrastructure.
- **Deliverables:** this documentation set. **Acceptance:** P001 §21; results in [PROJECT_STATUS](../10-project-governance/PROJECT_STATUS.md).

## P01 Full-stack foundation

- **Objective:** a running, tested skeleton from browser to database. Full detail in [PHASE_01_PLAN](PHASE_01_PLAN.md).

## P02 Brand identity and responsive design system

- **Objective:** one accessible set of components for all experiences. Full detail in [PHASE_02_PLAN](PHASE_02_PLAN.md), approved (D-018) and extended by Development Prompt 003 (D-024).
- **Scope:** revised brand colours, tokens, themes, Outfit, core components, public, organizer, attendee, scanner and owner console layouts, translation setup, component gallery, completion report with a Phase 03 plan.
- **Exclusions:** business screens with real or invented data; a redrawn logo.
- **Dependencies:** D-109, D-110, D-125; vector logo files (GAP-001). Can proceed with the approved pictures.
- **Security:** theme and language storage holds no personal data; content security policy stays strict.
- **Testing:** component tests, visual checks at all widths in both themes, automated accessibility and contrast.
- **Acceptance:** every component passes keyboard, contrast and 320px checks; no raw colours in components.

## P03 Authentication, tenancy and security

- **Objective:** safe identity and proven isolation before business data exists.
- **Scope:** registration, email verification, sign-in, recovery, multi-factor, sessions, tenants, memberships, roles, row-level security, audit, rate limits, email adapter, job worker. Added by Development Prompt 004 (D-030): custom roles, invitations, user management, devices, account settings, and the security boundary for platform staff.
- **Exclusions:** social sign-in, single sign-on, passkeys, the platform console, organizer onboarding.
- **Dependencies:** D-103, D-111, D-112, D-231; an email provider (D-216).
- **Testing:** isolation suite TEN-1 to TEN-7, role matrix, session and recovery abuse cases.
- **Acceptance:** S-1, S-2, S-5 and S-6 pass; an independent review of the isolation design is completed.

## P04 Platform owner console and SaaS governance

- **Objective:** SyncScore runs the platform from one console, without casual access to customer data. Full detail in [PHASE_04_PLAN](PHASE_04_PLAN.md).
- **Scope:** organizer and people registers, approvals by a second person, markets, plans and entitlements as settings, feature flags, verification queue, support cases, notices, legal document versions, dashboard, security centre, system health, audit search. Staff accounts and their required two-step sign-in come from P03 (D-141).
- **Exclusions:** charging, invoices, payment exceptions, events, signing in as a customer.
- **Dependencies:** D-146 to D-154, D-217, D-227.
- **Testing:** tenant users cannot reach any console endpoint; reason and time limit enforced.
- **Acceptance:** criteria in [PLATFORM_OWNER_CONSOLE](../05-functional-modules/PLATFORM_OWNER_CONSOLE.md).

## P05 Organizer onboarding, workspace and attendee identity

Detailed in the proposed [Phase 05 plan](PHASE_05_PLAN.md) (P006).

- **Objective:** an organizer sets up a workspace alone; attendees can prove a mobile number without an account.
- **Scope:** registration and the onboarding wizard, organizer types and requirements, business details, market and plan choice, verification documents, file storage, address, branding, preferences, team step, integration status, checklist, activation, dashboard; phone numbers, one-time codes, attendee identities, and the contract for event access and cleanup ([ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md)).
- **Exclusions:** agency multi-workspace tools, payment connection, events, live text messages until a provider is approved (D-238).
- **Dependencies:** Phase 04; D-158 to D-166, D-204, D-237 to D-243; storage approval; user validation (GAP-010).
- **Security:** upload rules (S-8); code limits and SMS pumping (R-021). Invitations come from P03 (D-141).
- **Testing:** onboarding end to end at 320px; a second market with other currency and timezone; P006 §54 and §55.
- **Acceptance:** P05-A1 to A12; five people unfamiliar with the product finish setup without help (Proposed).

## P06 Event Book, Event Studio, event lifecycle and publishing

Detailed in the proposed [Phase 06 plan](PHASE_06_PLAN.md) (P007).

- **Objective:** create, prepare, publish and run events safely, on one event record.
- **Scope:** categories, references, Event Studio with autosave, times and agenda, venues, capacity, registration and commercial settings as configuration, Event Book with dashboard, register and calendar, Event 360, event teams, approval, publishing with the public page, preview and registration QR (D-244), documents, the lifecycle from draft to archive, duplication, console view, entitlements, notices to the team. With the lifecycle: attendee event access, attendee sessions, the completion trigger and cleanup of temporary identities, built to the contract in [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md) (D-158, P006 §45). Event defaults come from the workspace preferences of P05.
- **Exclusions:** ticket categories, sales, payments, gates, the full Design Studio, discovery listings, recurring series (D-248), invitation lists and approval-based registration (P11).
- **Dependencies:** Phases 04 and 05; D-158, D-166, D-178 to D-187, D-212, D-223, D-239, D-244 to D-255; storage (D-237); an address (DEP-009) and hosting (GAP-050) for public pages; an SMS provider before attendee sign-in is hosted (D-238).
- **Testing:** lifecycle rules, simultaneous editing, daylight saving, lost connection during autosave, private event leakage, QR decoding; P007 §62 to §64, and every scenario of P006 §55 that needs an event, and all of §56.
- **Acceptance:** P06-A1 to A14. No work is lost on refresh; invalid transitions are refused by the backend.

## P07 Event Design Studio, promotional assets and discovery

Detailed in the proposed [Phase 07 plan](PHASE_07_PLAN.md) (P008).

- **Objective:** organizers make professional promotional artwork for their events on their own, on a phone or a computer, from the event's own facts; and the public finds published events. Named after P007 §70 O.
- **Scope:** Design Studio dashboard, template gallery and an original starter library, the structured design editor (D-256), event data binding with change detection, Quick Design and automatic drafts, brand kits and media library, the registration QR in designs, speakers and sponsors, posters, banners, social, invitations, countdowns and status designs, multi-format, approval and publication to the event page, background exports, share links, organizer templates, console template management, entitlements and attribution; discovery listings and search (D-257). The event page and registration QR move to P06 if D-244 is approved.
- **Exclusions:** AI generation, video, posting to social accounts, a template marketplace, ticket and pass designs with credentials (P08), press-certified print output (D-267), promoted listings.
- **Dependencies:** Phase 06; D-120, D-236 (answered by D-259), D-237 storage, D-244, D-256 to D-269; rendering libraries (GAP-054); fonts (GAP-055); original artwork (GAP-003, GAP-053).
- **Testing:** P008 §73 to §77: editor, event integration against PostgreSQL, exports with QR decoding, entitlements, cross-workspace access, unsafe documents and uploads; private event leakage; page weight on slow networks.
- **Acceptance:** P07-A1 to A15.

## P08 Registration, ticketing and attendee management

Detailed in the proposed [Phase 08 plan](PHASE_08_PLAN.md) (P009).

- **Objective:** people register for a published event with a verified mobile number and receive a secure digital ticket and pass, without overselling; organizers run forms, categories, inventory, orders, attendees and tickets.
- **Scope:** registration settings, form builder with conditional rules and versions, public registration, approvals and invitations, categories, sales windows, inventory pools and holds, waitlists, group bookings, orders with pricing snapshots, promotion codes, complimentary tickets, the issuance service, free tickets, paid orders up to pending payment, credentials and manual codes, ticket and pass artwork, delivery, attendee portal, resend, reissue, transfer, amendments, cancellations, Attendee Book, Ticket Book, organizer-assisted and bulk registration, reports, exports, payment and admission contracts. Transfers, promotion codes, approvals and invitations come forward from P11 and P15 if D-271 is approved.
- **Exclusions:** live payments, settlement, refund execution, scanner and admission, offline scanning, reserved seating, resale, video conferencing, wallet passes. Paid events stay unpublished until P09 (D-254).
- **Dependencies:** Phases 05 to 07; D-114, D-240 (replacing D-229), D-270 to D-286; an SMS provider (D-238); storage (D-237); legal input C-07 and C-11; tax guidance (GAP-056).
- **Testing:** P009 §86 to §91: overselling under parallel load, idempotent issuance, credential secrecy, cross-tenant and cross-event access, cleanup, printed QR quality (GAP-059).
- **Acceptance:** P08-A1 to A16, including TKT-1 to TKT-6; a free registration works from link to pass.

## P09 Payment integrations and financial integrity

- **Objective:** take money correctly and prove it.
- **Scope:** provider interface, first providers, callbacks, ledger, fees, refunds, reconciliation, exceptions, settlement tracking. P010 widens it to eight milestones (09.1 architecture, 09.2 orchestration, 09.3 first integrations with M-Pesa STK Push first, 09.4 allocation and ticketing, 09.5 reconciliation and ledger, 09.6 refunds and settlements, 09.7 governance, 09.8 QA), three collection models (D-295), organizer self-service integration and a provider marketplace.
- **Exclusions:** holding customer funds, unless approved; subscriptions.
- **Dependencies:** **D-201, C-03 and C-05 are hard gates**; D-202, D-207, D-209, D-219; provider agreements.
- **Testing:** PAY-1 to PAY-7, FIN-A to FIN-G, generated money cases, provider outage.
- **Acceptance:** a full sandbox day reconciles with no unexplained difference; small live payments and refunds reconcile.
- **Approval:** product owner, accountant and legal adviser.

## P10 Access control and scanner

- **Objective:** fast, safe entry.
- **Scope:** scanner PWA, gates, agents, devices, manual codes, overrides, re-entry, live counts. P011 widens it to eight milestones (10.1 architecture, 10.2 admission engine, 10.3 scanner, 10.4 personnel and devices, 10.5 gates, zones and sessions, 10.6 operational controls, 10.7 attendance and governance, 10.8 QA), with access zones, sessions, multi-day passes, check-out, corrections, security alerts, a live feed and an event command centre (D-298).
- **Exclusions:** offline admission (an assessment only, D-300), certified hardware, biometrics, turnstiles and door locks, location tracking, full workforce and incident management. Zones and sessions leave this list if D-298 is approved.
- **Dependencies:** D-297 to D-303 (D-299 revises D-230); real test devices (DEP-008); dependency approval for the QR decoder.
- **Testing:** ACC-1 to ACC-9, real phones, poor light, weak networks.
- **Acceptance:** all ACC criteria; a rehearsal with at least two gates. Then the free-event pilot.

## P11 Event operations

- **Objective:** plan, staff, run and close each event.
- **Scope:** P012 in nine milestones (D-307): 11.1 architecture, 11.2 workforce and departments, 11.3 tasks and readiness, 11.4 programme and participants, 11.5 partners and logistics, 11.6 walk-in registration, 11.7 incidents and command centre, 11.8 event closure, 11.9 QA. See [EVENT_OPERATIONS](../05-functional-modules/EVENT_OPERATIONS.md). Zones and sessions move to P10 (D-298); promotion codes and invitation or approval registration to P08 (D-271); marketing campaigns, referrals and SMS or WhatsApp marketing to P15.
- **Exclusions:** payroll, procurement, ledger, payouts, emergency or crowd-safety systems, biometrics, offline money or admission (P012 §129); partner lead sales until consent rules exist (GAP-015).
- **Dependencies:** P06 agenda and completion, P08 orders and issuance, P09 verified payment, P10 admission engine; D-307 to D-320 (D-311 changes the money rule for cash); object storage (DEP-014); malware scanning (GAP-062); SMS providers for more than email (DEP-011, DEP-015).
- **Testing:** P012 §120 to §126 against real PostgreSQL, including concurrent walk-in and online purchase of the last ticket, concurrent booth and resource allocation, repeated completion, and one mobile number across active events.
- **Acceptance:** P012 §130. Before the pilot, walk-in registration with verified payment and the closure steps completion needs (D-307, D-204); the rest may follow launch.

## P12 Analytics, finance and subscriptions

- **Objective:** insight and platform revenue.
- **Scope:** dashboard, reports, expenses, profitability, plans, subscriptions, invoices.
- **Exclusions:** predictive analytics.
- **Dependencies:** D-202, D-226, C-05.
- **Testing:** every report total against the ledger; plan changes and failed renewals.
- **Acceptance:** FIN-G; each figure has a published definition.

## P13 Comprehensive QA, UAT and production readiness

- **Objective:** evidence that the product is ready.
- **Scope:** full regression, load, penetration test, accessibility audit, recovery drill, UAT, runbooks, legal documents.
- **Exclusions:** new features.
- **Dependencies:** external testers, pilot organizers, production budget.
- **Acceptance:** [UAT_ACCEPTANCE_CRITERIA](../08-quality-assurance/UAT_ACCEPTANCE_CRITERIA.md); no open critical or high defects.

## P14 Controlled commercial launch

- **Objective:** serve a limited group of paying organizers well.
- **Scope:** production release, approved organizers, monitoring, support, daily reconciliation.
- **Exclusions:** open sign-up until controls are proven.
- **Dependencies:** compliance items closed or formally accepted; D-202; D-208.
- **Acceptance:** agreed period with no S1 incident and all payments reconciled.

## P15 Post-launch enhancements and global expansion

- **Objective:** grow on evidence.
- **Candidates:** agency workspaces, recurring events, transfers, more markets and languages, white label, public API, offline admission study, AI assistance, marketing campaigns, referrals and SMS or WhatsApp marketing (moved from P11, D-307).
- **Acceptance:** each candidate gets its own plan, case and approval.
