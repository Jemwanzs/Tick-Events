# Development prompt register

**Status:** Current on 2026-12-29.

Each main development prompt from the product owner gets the next sequential reference. Its sections are cited as P00n §n throughout the documents. Requirements taken from a prompt are in [PRODUCT_REQUIREMENTS](../01-product/PRODUCT_REQUIREMENTS.md) and traced in [REQUIREMENTS_TRACEABILITY](REQUIREMENTS_TRACEABILITY.md). Conflicts between prompts are settled in the [decision log](DECISION_LOG.md#conflicts-found-in-source-material).

| Ref | Title | Received | Phase | Status |
|---|---|---|---|---|
| P001 | Project planning and initialization | 2026-12-12 | P00, and the baseline for all phases | Complete: Phase 00 approved (D-015) |
| P002 | Full-stack foundation, brand foundation and deployment preparation | 2026-12-13 | P01 | Complete: Phase 01 approved (D-018) |
| P003 | Brand identity, responsive design system and application experience foundation | 2026-12-14 | P02 | Built; approved (D-027). Extends the approved [Phase 02 plan](../07-development/PHASE_02_PLAN.md) (D-024) |
| P004 | Authentication, multi-tenancy, identity management and security | 2026-12-17 | P03 | In progress. Extends the approved [Phase 03 plan](../07-development/PHASE_03_PLAN.md#amendment-development-prompt-004) (D-030). [Full text](prompts/P004.md) |
| P005 | Platform owner console, global administration and SaaS governance | 2026-12-17 | P04 | Planned in the approved [Phase 04 plan](../07-development/PHASE_04_PLAN.md) (D-031, D-032). Starts after Phase 03. [Full text](prompts/P005.md) |
| P006 | Self-service organizer onboarding, business registration, attendee identity and workspace configuration | 2026-12-18 | P05 | Planned in the proposed [Phase 05 plan](../07-development/PHASE_05_PLAN.md), awaiting approval. Starts after Phase 04. [Full text](prompts/P006.md) |
| P006A | Full-stack deployment audit and Railway verification | 2026-12-20 | Checkpoint inside P03 | Audit done. A private staging copy of the API and database was approved and made the same day (D-177). The message ended in the middle of §13 E. [Full text](prompts/P006A.md) |
| P007 | Event Book, Event Studio, event lifecycle management and publishing engine | 2026-12-21 | P06 | Planned in the proposed [Phase 06 plan](../07-development/PHASE_06_PLAN.md), awaiting approval. Starts after Phase 05. [Full text](prompts/P007.md) |
| P008 | Event Design Studio, automated branding, promotional assets and template management | 2026-12-24 | P07 | Planned in the proposed [Phase 07 plan](../07-development/PHASE_07_PLAN.md), awaiting approval. Starts after Phase 06. [Full text](prompts/P008.md) |
| P009 | Dynamic registration forms, Attendee Book, ticket categories, ticket inventory, orders and digital ticketing engine | 2026-12-24 | P08 | Planned in the proposed [Phase 08 plan](../07-development/PHASE_08_PLAN.md), awaiting approval. Starts after Phase 07. [Full text](prompts/P009.md) |
| P010 | Global payment gateway architecture, M-Pesa STK Push, card and bank payments, financial transactions, reconciliation, refunds and organizer settlements | 2026-12-28 | P09 | Recorded; to be planned in a Phase 09 plan once Phase 08 is planned in full and D-201 is settled. Starts after Phase 08 and the owner's approval. Four concept images came with it. [Full text](prompts/P010.md) |
| P011 | Access control, QR scanning, manual admission codes, scanner personnel, gate management and real-time attendance | 2026-12-28 | P10 | Recorded; to be planned in a Phase 10 plan once Phase 08 is planned in full. Starts after Phase 08 and the owner's approval, before or after Phase 09 (roadmap adjustment 7). Nine concept images came with it, one a preview of P012. [Full text](prompts/P011.md) |
| P012 | Event operations, workforce, tasks, programmes, incidents, walk-in registration and the operational command centre | 2026-12-29 | P11 | Recorded; to be planned in a Phase 11 plan once Phases 08 to 10 are planned. Starts after them and the owner's approval. Eleven concept images came with it, one a preview of P013. [Full text](prompts/P012.md) |

## P003 section map

P003 asks for Phase 02 to continue under a revised brand direction, with two more application shells and a wider component set. Where it repeats the approved Phase 02 plan, the work already merged stands. The amendment and new milestones are in [PHASE_02_PLAN](../07-development/PHASE_02_PLAN.md#amendment-development-prompt-003).

| § | Subject | Where it is handled | State on 2026-12-14 |
|---|---|---|---|
| 1, 35 | Standing instructions, approved stack | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged; no substitution |
| 2 | Review Phase 00 and Phase 01 | [PROJECT_STATUS](PROJECT_STATUS.md) | Both approved; CI green on `main` |
| 3 | Revised brand direction: TE ticket monogram, pink to gold gradient, no checkmark | D-024, D-235; [BRAND_GUIDELINES](../03-brand-and-design/BRAND_GUIDELINES.md) | The approved TE logo (D-017) is the reference (D-235). Interface colours move to the logo's palette in P02-M9 |
| 4 | Brand asset system and icon sizes | P02-M9; [BRAND_ASSET_REGISTER](../03-brand-and-design/BRAND_ASSET_REGISTER.md) | Vector, light, transparent and single-colour masters still missing (GAP-001) |
| 5 | Revised colour system | P02-M9; D-125 | Contrast-tested values approved 2026-12-15 (D-025) |
| 6 | Central design tokens | [DESIGN_TOKENS](../03-brand-and-design/DESIGN_TOKENS.md); P02-M9 adds missing groups | Mostly built (P02-M2); tenant theme scopes to add |
| 7 | Typography | P02-M2 | Built: Outfit, type scale, tabular figures |
| 8 | Light, dark and system themes | P01, P02-M2 | Built, no flash on load; re-checked with the new palette in P02-M9 |
| 9 | Mobile first, nine widths | [RESPONSIVE_TEST_MATRIX](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md) | Built and tested for each milestone |
| 10 | Five application shells | P02-M7 (public, workspace, console); P02-M10 (attendee, scanner) | All five built as layouts, previewed in developer builds |
| 11 | Public website foundation | P02-M7; P02-M11 adds hero, feature and event card components (moved from P02-M10, which covered the shells) | Header, hero, feature and event cards, and footer link areas built; proposed homepage previewed. No public pages yet; social metadata waits for a public address |
| 12 | Workspace shell: collapsible sidebar, breadcrumbs, header placements | P02-M7; P02-M10 | Built: sidebar that collapses to the rail, breadcrumbs, page header with actions area, placements in previews, "Powered by" line |
| 13 | Organizer navigation groups | P02-M10 | Regrouped to §13 with module ids M01 to M20 and permission metadata |
| 14 | Owner console groups | P02-M10 | Regrouped to §14: five groups, 18 items, `X05.*` ids |
| 15 | Attendee portal shell | P02-M10 | Layout built; menu approved (D-127) |
| 16 | Scanner shell | P02-M10 | Layout built with connection state and labelled demonstration results. No camera, validation or offline admission (D-012) |
| 17 | Component library | P02-M3 to M6; P02-M11 adds what the shells use | Built, except what no screen needs yet: [coverage](../03-brand-and-design/DESIGN_SYSTEM.md#coverage-of-p003-17) |
| 18 | Button hierarchy and states | P02-M3 | Built, with "Nothing to save" and the unsaved-change warning |
| 19 | Forms and validation | P02-M4 | Built, with steps and unsaved-change detection |
| 20 | Data registers | P02-M6 | Built, with selection, bulk actions and an error state |
| 21 | Analytics cards and chart containers | P02-M11 | Built: metric cards, chart frame and bar chart, without a chart library |
| 22 | Dialogs and drawers | P02-M5 | Built |
| 23 | Event Design Studio preparation | P02-M12, documentation only | Documented: [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md). Nothing built |
| 24 | Accessibility | Every milestone | Automated checks run; manual checks not done |
| 25 | Motion | P02-M2 tokens; reduced motion respected | Built |
| 26 | Performance | `check:size` in CI | 123.0 KB of 150 KB; baseline in the [report](../07-development/PHASE_02_REPORT.md#g-technical-and-regression-checks) |
| 27 | Component showcase | Gallery (P02-M1 onward) | Built, developer builds only |
| 28 | Implementation sequence | [PHASE_02_PLAN](../07-development/PHASE_02_PLAN.md#amendment-development-prompt-003) | Mapped to milestones |
| 29 | Automated testing | CI's five required checks | Running on every pull request |
| 30 | Documentation | Every milestone | Ongoing |
| 31 | Scope boundaries | PHASE_02_PLAN scope | Unchanged |
| 32 | Acceptance criteria | P02-A1 to A8, plus P02-A9 to A12 from P003 | Evidenced in the [report](../07-development/PHASE_02_REPORT.md#acceptance-criteria); P02-A3 partly met |
| 33 | Git and release | D-020, D-117 | Unchanged |
| 34 | Completion report, screenshots, Phase 03 plan | P02-M13 | Not started |
| Preamble | Railway project linked to the repository; custom domains to come | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project); D-126 | Corrected (D-126): tested web image, Amsterdam, waits for CI. Domain steps ready |

## P004 section map

P004 restates Phase 03 and widens it. Four milestones were already merged when it arrived; they meet the parts it repeats and are kept. The amendment, with the new milestones, is in [PHASE_03_PLAN](../07-development/PHASE_03_PLAN.md#amendment-development-prompt-004). "Merged" below means built in the API and tested; screens follow in P03-M7 and P03-M11.

| § | Subject | Where it is handled | State on 2026-12-17 |
|---|---|---|---|
| 1, 48 | Standing instructions, approved stack | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged; no substitution |
| 2 | Review Phases 00 to 02 | [PROJECT_STATUS](PROJECT_STATUS.md), [PHASE_02_REPORT](../07-development/PHASE_02_REPORT.md) | All three approved. Open from P02: screen reader, real phones, real Safari (GAP-032) |
| 3 | Objective, 20 items | Amended plan | 9 merged at least in part, the rest planned |
| 4 | One identity per person; rights per workspace | [0002_tenancy.sql](../../backend/migrations/0002_tenancy.sql), [0005_accounts.sql](../../backend/migrations/0005_accounts.sql) | Merged. No role is stored on a person. Staff accounts: D-140 |
| 5 | Workspace as tenant; organizer types | P03-M5; types with onboarding in P05 | Table merged; types planned |
| 6 | Tenant lifecycle and separate statuses | P03-M5, D-142 | Only active and suspended so far. Effects on public pages, tickets and refunds: D-227 |
| 7 | Tables and migrations | [DATA_DICTIONARY](../04-architecture/DATA_DICTIONARY.md) | Our names differ where the content is the same; see the amendment |
| 8 | Tenant isolation | [MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md), ADR 0005 | Merged in the database; endpoints with P03-M5 |
| 9 | Registration | P03-M4; form in P03-M7 | Merged. First and last name: D-137. Terms: acceptance built (D-326), texts missing (GAP-040) |
| 10 | Email verification | P03-M4; changing an address in P03-M6 | Merged except the change of address |
| 11 | Sign-in | P03-M4; screen in P03-M7 | Merged. Remember me: D-143 |
| 12 | Passwords | P03-M4; P03-M6; P04 | Merged, with a minimum of 12, then 15 (D-136). Lowered to 8 with two-step sign-in for every account (D-288), Implemented. Upgrading old hashes: P03-M6 |
| 13 | Password recovery | P03-M4 | Merged in full |
| 14 | Session architecture | ADR 0006, P03-M4 | Merged in full |
| 15 | Session management | P03-M4; "all sessions" in P03-M6; screen in P03-M7 | Merged without place (D-135). An administrator signs a member out of their workspace only: P03-M9, Implemented (D-172) |
| 16 | Devices and security preferences | P03-M6; workspace policies later | Planned (D-144). Device-only access and session limits per workspace are prepared, not built |
| 17 | Two-step sign-in | P03-M6; enforced per workspace in P03-M9, for staff in P03-M10; for every account in P04 | Merged for accounts, workspaces (D-171) and staff. Required for every workspace (D-288): Implemented |
| 18 | Membership and its history | P03-M9 | Implemented: active, suspended and ended, with reasons and history. "Invited" is the invitation, not a membership |
| 19 | Workspace switcher | API in P03-M5; screen in P03-M11 part 1 | Implemented |
| 20 | Roles, custom roles | P03-M5, D-138 | API Merged (P03-M5). Screens Implemented (P03-M11 part 2) |
| 21 | Nine role templates | P03-M5, D-139 | Eight match the approved roles (D-028); one differs |
| 22 | Permission names | P03-M5 | Planned. Names for later modules are reserved in the documents, not in code |
| 23 | Roles and permissions screen | P03-M11 | Implemented (part 2): roles, custom roles, a member's roles and permissions with an optional end |
| 24 | Invitations | P03-M9 (moved from P05, D-141); screens in P03-M11 part 1 | Implemented |
| 25 | User register | API in P03-M9; screen in P03-M11 part 1 (moved from P05, D-141) | Implemented, except assigning roles (part 2) |
| 26 | Platform owner boundary | P03-M10 (moved from P04, D-141), D-140, D-173 to D-176 | API Implemented. The console itself stays in P04 |
| 27 | Ownership protection | P03-M9 | The last owner cannot leave or be removed (Merged). Transfer needs both people (Merged, D-169; screens Implemented in P03-M11 part 2). Only the server can appoint the first platform owner (Implemented, D-174). Changing staff, with approval by a second person: P04-M2 (D-147) |
| 28 | Temporary event personnel | P03-M5 gives role grants an end time; events and gates in P06 and P10 | Planned; no event tables |
| 29 | Attendee identity | [ATTENDEE_PORTAL](../05-functional-modules/ATTENDEE_PORTAL.md#getting-in), D-229 | Documented; built in P08 |
| 30 | My Account | P03-M6 (API), P03-M7 (screens) | Implemented. Photo waits for file storage in P05; notification preferences wait for optional messages |
| 31 | Global readiness | [GLOBALIZATION](../04-architecture/GLOBALIZATION.md) | Holds so far; language, time zone and country settings in P03-M6 |
| 32 | Transactional email | P03-M3; templates in P03-M6 | Merged with plain text, retries and one delivery per message. HTML versions planned. Real sending waits for a domain (DEP-009) |
| 33 | Security notifications | P03-M4 (password); P03-M6 and M9 (the rest) | First one merged |
| 34 | Audit trail | P03-M2; each action adds its own; a workspace's history page in P03-M11 part 3 | Merged. The history page is Implemented. Failed sign-ins and outcome: D-145 |
| 35 | Security centre | P03-M11 part 3 for a workspace; staff view in P04 | Implemented for a workspace, with real figures only: who has two-step sign-in, and requiring it. Sessions, devices and failed sign-ins belong to each person's own account (P03-M7) |
| 36 | Authorization in the API | P03-M4 (signed in), P03-M5 (membership, permission, resource) | First half merged |
| 37 | Abuse prevention | P03-M4; invitations in P03-M9 | Merged for accounts, Implemented for invitations. Trusting the host's address header: GAP-036 |
| 38 | Privacy | [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md), D-203, D-215 | Documented; needs legal advice. No compliance is claimed |
| 39 | Mobile-first screens | P03-M7, P03-M11 | Implemented with the P02 components |
| 40 | Sequence | Amended plan | Mapped to our milestones |
| 41 | Test scenarios | [Phase 03 report](../07-development/PHASE_03_REPORT.md#p004-41-scenarios) | 61 of 62 have a test; injection is covered by design and partial tests |
| 42 | Regression | CI's five checks on every pull request | Running |
| 43 | Documents | [Where each one lives](#documents-named-in-p004) | Existing documents are extended, not copied |
| 44 | Scope boundaries | Amended plan | Same as our own exclusions |
| 45 | Acceptance criteria | P03-A1 to A8, plus P03-A9 to A14 | [Report](../07-development/PHASE_03_REPORT.md#acceptance-criteria): all met; P03-A8 by the owner's sign-off (D-034) |
| 46 | Git and release | D-020 | Unchanged. One pull request for each milestone |
| 47 | Completion report | [PHASE_03_REPORT](../07-development/PHASE_03_REPORT.md) | Awaiting approval; work stops until then |

### Documents named in P004

P004 §43 asks to adapt existing paths rather than copy documents.

| P004 name | Here |
|---|---|
| IDENTITY_ARCHITECTURE, AUTHENTICATION, SESSION_MANAGEMENT, DEVICE_MANAGEMENT, MFA_SECURITY, ACCOUNT_RECOVERY, AUDIT_TRAIL | [SECURITY_ARCHITECTURE](../06-security-and-compliance/SECURITY_ARCHITECTURE.md), one section each |
| AUTHORIZATION, ROLE_PERMISSION_MATRIX | [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) |
| PLATFORM_ADMIN_SECURITY | [PLATFORM_OWNER_CONSOLE](../05-functional-modules/PLATFORM_OWNER_CONSOLE.md) |
| SECURITY_THREAT_MODEL | [THREAT_MODEL](../06-security-and-compliance/THREAT_MODEL.md) |
| EMAIL_ARCHITECTURE | [INTEGRATION_ARCHITECTURE](../04-architecture/INTEGRATION_ARCHITECTURE.md#email) |
| PRIVACY_AND_DATA_PROTECTION | [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md) |
| DATABASE_SCHEMA | [DATABASE_ARCHITECTURE](../04-architecture/DATABASE_ARCHITECTURE.md), [DATA_DICTIONARY](../04-architecture/DATA_DICTIONARY.md) |
| API_SPECIFICATION | [API_STANDARDS](../04-architecture/API_STANDARDS.md) and the generated [openapi.json](../../backend/openapi.json) |
| BUG_REGISTER | The defects section of [PROJECT_STATUS](PROJECT_STATUS.md#defects) |
| The others | Under the same name |

## P005 section map

P005 describes Phase 04. It arrived while Phase 03 was being built and itself asks for Phase 03 to be complete first (§2, §51), so it is planned now in [PHASE_04_PLAN](../07-development/PHASE_04_PLAN.md) and built after the Phase 03 report is approved. Every row without another state is Planned.

| § | Subject | Where it is handled | Note on 2026-12-17 |
|---|---|---|---|
| 1, 51 | Standing instructions | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged stack. "Fix the root cause" added to the workflow |
| 2 | Review Phases 00 to 03 | P04-M1 | P03 is in progress: M1 to M4 of eleven milestones merged |
| 3 | Objective | Plan | – |
| 4 | Navigation | P04-M1, D-152 | Replaces the menu of P003 §14. Deferred modules are not shown |
| 5 | Security boundary | P03-M10, then P04-M1 | – |
| 6 | Global dashboard | P04-M8 | "System availability" needs monitoring (GAP-042). Until then only the present state is shown |
| 7 | Tenant register | P04-M3 | Event and sales columns come with P06 and P09 |
| 8 | Organizer 360 | P04-M3 | Documents with file storage in P05; events in P06 |
| 9 | Tenant lifecycle | P03-M5 (states), P04-M3 (operations) | Service continuity: D-227 |
| 10 | Provisioning | P04-M3 | Uses invitations from P03-M9 |
| 11 | Verification | P04-M6 | Organizers send documents in P05. Not a regulatory approval. Part 3a implemented: organizer types and requirements configured in the console, a requirement never changing once added, and what applies to a type, country, plan and ticket selling (D-327). Part 3b implemented: one case per workspace keeping what applied, the queue with filters, steps with reasons and evidence in words, verify and reject needing approve, expiry derived, and the workspace reading its own case (D-328) |
| 12 | People register | P04-M3 | No signing in as a customer: D-217 |
| 13 | Platform administrators | P03-M10, P04-M2 | Eighth role, Compliance: D-146 |
| 14 | Plans and pricing | P04-M5 part 1 (D-304) | Implemented: versions that never change once published |
| 15 | Example prices | [PRICING_STRATEGY](../02-business/PRICING_STRATEGY.md) | Kenyan figures match ours; international ones added. Not approved prices (D-202) |
| 16 | Entitlements | P04-M5, D-150 | Part 1 records the 14 keys per version (D-304); part 2 builds the one evaluation service every module asks (D-305), which no module uses yet |
| 17 | Feature flags | P04-M5, D-150 | Part 3 (D-321, D-322): flags with a general setting, a stop and rules for a workspace, plan or country, in the order of D-150, and the one flag service, which no module asks yet |
| 18 | Subscriptions | P04-M5 records; charging in P12 | Part 2 (D-305): assignment, scheduled changes, trials and cancellation, with history. No charge, renewal or automatic status |
| 19 | Discounts | P04-M5 | Part 4a (D-323): stacking rules and calculation order in the one calculator, refusing a result below zero. Part 4b (D-324): the register of discounts and overrides with every field §19 lists, each waiting for a second person, terms fixed once asked, feeding quotes; no invoice or settled transaction changes. Usage limits are recorded until orders and invoices exist. Promotion codes for tickets stay in P11 |
| 20 | Billing and revenue | [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md) | Contracts only (D-323): the kinds of money kept apart and what later phases call. Ticket money is not SyncScore revenue |
| 21 | Markets | P04-M4 part 1 | Implemented (D-294): planned by default, opening needs a second person, checklist kept. Nothing reads markets until P05 |
| 22 | Currencies | P04-M4 part 1 | Implemented: ISO 4217 register with decimal places from `money.rs`; no exchange rates |
| 23 | Languages | P04-M4 part 1 | Implemented: BCP 47 register with direction and translation state. The interface ships English only; right-to-left not checked |
| 24 | Integration registry | P04-M4 part 2 | Implemented (D-296): one entry per provider, category and environment, with markets, currencies, notes and a version. Status is available, configured or disabled; verified, tested, operational and degraded wait for adapters and health checks (P09, P11). No provider connections |
| 25 | Integration secrets | P04-M4 part 2 | Implemented (D-296): sealed on arrival, never returned or logged, not even readable by the application login; replaced with a second person, revoked at once, erased when no longer usable. Organizers' own credentials arrive in P09 with `tenant_id` |
| 26 | Events overview | P06 | Described only; no event tables |
| 27 | Support centre | P04-M7 | Part 1 implemented (D-329): cases owned by the person who opens them, the console queue, replies signed by support, internal notes apart, emails without the words. Attachments with file storage in P05; a contact route for people who cannot sign in waits for DEP-009 |
| 28 | Support access | D-217 | Deferred: no access to customer workspaces in P04 |
| 29 | Communications | P04-M7 | Inside the product. Email waits for a domain |
| 30 | Banners | P04-M7 | – |
| 31 | Brand and templates | P04-M7 | Approved logo unchanged; light version missing (GAP-001) |
| 32 | Legal documents | P04-M6 | The tool, not the texts (GAP-040). Part 1 implemented: versions, a recorded review, publishing by a second person, published versions never change (D-325). Part 2 implemented: public pages, acceptance on registration and when a version comes into force, evidence that never changes (D-326) |
| 33 | Security centre | P04-M8 | Uses events recorded since P03-M2 |
| 34 | System health | P04-M8 | – |
| 35 | Audit | P03-M2 (Implemented), P04-M8 (search) | – |
| 36 | Second approval | P04-M2, D-147, D-148 | – |
| 37 | Global settings | P04-M2 | – |
| 38 | Maintenance | P04-M7 for notices | Switching services off: designed in P13, when admission and payments exist |
| 39 | Tables | [Plan](../07-development/PHASE_04_PLAN.md#data) | – |
| 40 | Integration between modules | [Plan](../07-development/PHASE_04_PLAN.md#design-rules) | Queue in PostgreSQL (D-112) |
| 41 | Permissions | P04-M1 | `platform.*`, as named in P005 |
| 42 | Mobile-first screens | Every milestone | P02 components |
| 43 | Sequence | Plan | Same parts; approvals and settings moved forward |
| 44 | Test scenarios | P04-A14 | – |
| 45 | Regression | CI's five checks | Running today for P01 to P03 |
| 46 | Documents | [Below](#documents-named-in-p005) | – |
| 47 | GitHub and Railway | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project) | The project has one service, the web app. **There is no backend service or database on Railway to preserve**; adding them needs approval |
| 48 | Scope boundaries | Plan | – |
| 49 | Acceptance criteria | P04-A1 to A16 | – |
| 50 | Completion report | P04-M9 | Then work stops for approval of P05 |

### Documents named in P005

Existing documents are extended. A new one is written with its milestone, when there is something true to say in it.

| P005 name | Here |
|---|---|
| GLOBAL_ADMINISTRATION, ORGANIZER_VERIFICATION, SUPPORT_CENTRE, PLATFORM_COMMUNICATIONS, ADMINISTRATIVE_APPROVALS, LEGAL_DOCUMENT_MANAGEMENT | [PLATFORM_OWNER_CONSOLE](../05-functional-modules/PLATFORM_OWNER_CONSOLE.md), one section each; split out when a section outgrows it |
| TENANT_LIFECYCLE | [PHASE_03_PLAN](../07-development/PHASE_03_PLAN.md#workspace-states-d-142), then [MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md) |
| COMMERCIAL_MODEL | [BUSINESS_MODEL](../02-business/BUSINESS_MODEL.md) |
| PLANS_AND_PRICING | [PRICING_STRATEGY](../02-business/PRICING_STRATEGY.md) |
| FEATURE_ENTITLEMENTS, FEATURE_FLAGS, SUBSCRIPTION_ARCHITECTURE | One new specification with P04-M5 |
| COUNTRY_AND_MARKET_MANAGEMENT, CURRENCY_MANAGEMENT | [GLOBALIZATION](../04-architecture/GLOBALIZATION.md) |
| INTEGRATION_REGISTRY | [INTEGRATION_ARCHITECTURE](../04-architecture/INTEGRATION_ARCHITECTURE.md) |
| PLATFORM_SECURITY | [SECURITY_ARCHITECTURE](../06-security-and-compliance/SECURITY_ARCHITECTURE.md), [THREAT_MODEL](../06-security-and-compliance/THREAT_MODEL.md) |
| SYSTEM_MONITORING | [OBSERVABILITY](../09-infrastructure/OBSERVABILITY.md) |
| DATABASE_SCHEMA, API_SPECIFICATION | As for [P004](#documents-named-in-p004) |
| The others | Under the same name |

## P006 section map

P006 describes Phase 05. It arrived while Phase 03 was being built, and asks for Phases 03 and 04 to be complete first (§2, §63), so it is planned now in the proposed [PHASE_05_PLAN](../07-development/PHASE_05_PLAN.md) and built after the Phase 04 report is approved. Five concept images came with it (IMG-27 to IMG-31). Every row without another state is Planned.

| § | Subject | Where it is handled | Note on 2026-12-18 |
|---|---|---|---|
| 1, 63 | Standing instructions | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged stack. The attendee rule is added to CLAUDE.md |
| 2 | Review Phases 00 to 04 | P05-M1 | P03 is in progress (M1 to M5 merged, M6 in review); P04 not started |
| 3 | Two journeys | [Plan](../07-development/PHASE_05_PLAN.md#objective) | – |
| 4 | Persistent and temporary identities | [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md#two-kinds-of-identity), D-159 | Replaces the attendee account planned for P08 |
| 5 | Entry points on the public site | P05-M2 for organizers; P06 and P07 for attendees | Attendee links need events. No dead buttons (P002) |
| 6 | Organizer registration | P03-M4 (Implemented in the API), P03-M7 (screens), P05-M2 | First and last name and country exist since P03-M6; mobile number: D-241; terms: GAP-040 |
| 7 | Onboarding wizard | P05-M2 to M6, D-163 | The draft workspace holds the progress |
| 8 | Organizer types | P05-M2, D-164 | Configured in the console; an addition to P04-M6. The console part is implemented (P04-M6 part 3a, D-327); onboarding offers the types in P05-M2 |
| 9 | Business details | P05-M2 | Fields by rule; no Kenyan identifiers assumed |
| 10 | Country and market | P05-M2, from P04-M4 | – |
| 11 | Plan choice | P05-M3, from P04-M5 | Nothing charges until P12 |
| 12 | Verification | P05-M4, the P04-M6 queue | Not a regulatory approval (P005) |
| 13 | Documents | P05-M4, D-162 | Needs storage (D-237, GAP-045) |
| 14 | Review integration | P05-M4 | One case for both sides |
| 15 | Provisioning | P05-M2, D-163 | Request key; complete or absent |
| 16 | Branding | P05-M5 | Logo upload needs storage |
| 17 | Preferences | P05-M5 | Event defaults are read by P06, not copied |
| 18 | Workspace address | P05-M2, D-165 | `/o/{slug}` |
| 19 | Team invitations | P03-M9 (Planned), P05-M5 | No second invitation service |
| 20 | Integration setup | P05-M5, from P04-M4 | Status only; connections in P09 and P11 |
| 21 | Onboarding status and activation | P05-M3, P05-M6, D-243 | Apart from the workspace state |
| 22 | Checklist | P05-M6 | "Create first event" unavailable until P06 |
| 23 | Dashboard | P05-M6 | No event or money figures until their phases |
| 24, 25 | Attendee sign-in | P05-M7 (codes, identities), P06 (event access), D-240 | Replaces D-229 |
| 26 | Phone numbers | P05-M7, D-160 | Backend library needs approval |
| 27 | One-time codes | P05-M7, D-161 | Live delivery blocked (GAP-044, D-238) |
| 28, 30 | Many events per number | [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md#event-access-and-sessions-p006-28-to-31) | Unique per event and identity only |
| 29 | Event-scoped identity | P06, D-158 | Needs events; contract written now |
| 31 | Attendee sessions | P06, D-159 | – |
| 32 | Returning attendees | P06 | – |
| 33 | Attendee profile | P08 registration forms | Nothing stored on the identity |
| 34 | Group bookings | P08 | The number is the booking contact, not a ticket |
| 35, 37 | Completion and other events | P06, [contract](../05-functional-modules/ATTENDEE_IDENTITY.md#completion-contract-with-p06-p006-35-42-45) | – |
| 36, 38, 39 | Deletion and retention | [Deletion table](../05-functional-modules/ATTENDEE_IDENTITY.md#what-is-deleted-and-when-d-242-p006-36-to-39), D-166, D-242 | Periods need counsel (GAP-046) |
| 40 | Event states | D-239, P06 | – |
| 41 | After the event | D-240, P08 | Numbers are reassigned |
| 42 | Cleanup service | P06, D-166 | Existing job queue |
| 43 | Cleanup summary | P06; console totals in P06 | Counts only |
| 44 | Reopening | P06 | No recreated identities |
| 45 | Contract for later phases | [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md) | – |
| 46 | Registration QR and admission QR | D-008, P07, P08 | Unchanged |
| 47 | Privacy between organizers | P06, P08 | No search by number |
| 48 | Tables | [Plan](../07-development/PHASE_05_PLAN.md#data) | Adapted to existing tables |
| 49 | Integration between modules | [Plan](../07-development/PHASE_05_PLAN.md#design-rules) | – |
| 50 | Notifications | P05-M6 for organizers; codes in P05-M7 | No marketing from attendance |
| 51 | Screens | Every milestone; IMG-27 to IMG-31 | Concepts; the approved logo replaces their wordmark |
| 52 | Abuse prevention | P05-M7, R-021 | – |
| 53 | Sequence | [Milestones](../07-development/PHASE_05_PLAN.md#milestones) | Same parts; event-bound ones in P06 (D-158) |
| 54 to 56 | Test scenarios | P05-A11, [list](../05-functional-modules/ATTENDEE_IDENTITY.md#tests) | §56 in P06 |
| 57 | Regression | CI's five checks | – |
| 58 | Documents | [Below](#documents-named-in-p006) | – |
| 59 | GitHub and Railway | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project) | One web service only; adding the API and database needs approval (D-153). No SMS service without approval |
| 60 | Scope boundaries | [Plan](../07-development/PHASE_05_PLAN.md#scope) | – |
| 61 | Acceptance criteria | P05-A1 to A12 | – |
| 62 | Completion report | P05-M8 | Then work stops for approval of P06 |

### Documents named in P006

Existing documents are extended. A new one is written with its milestone, when there is something true to say in it.

| P006 name | Here |
|---|---|
| PROMPT_006 | [prompts/P006.md](prompts/P006.md) |
| ORGANIZER_ONBOARDING, ORGANIZER_REGISTRATION, WORKSPACE_PROVISIONING, WORKSPACE_CONFIGURATION, ORGANIZER_ACTIVATION | [PHASE_05_PLAN](../07-development/PHASE_05_PLAN.md) now; [ORGANIZER_WORKSPACE](../05-functional-modules/ORGANIZER_WORKSPACE.md) as each part is built |
| ATTENDEE_IDENTITY_ARCHITECTURE, MOBILE_OTP_AUTHENTICATION, EVENT_SCOPED_ACCESS, MULTI_EVENT_ATTENDEE_ACCESS, TEMPORARY_ACCOUNT_LIFECYCLE, EVENT_COMPLETION_POLICY, ATTENDEE_ACCOUNT_CLEANUP | [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md), one section each; split out when a section outgrows it |
| DATA_RETENTION_POLICY, DATA_DELETION_MATRIX, PRIVACY_AND_DATA_PROTECTION | [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md), with the attendee table in ATTENDEE_IDENTITY |
| REGISTRATION_ARCHITECTURE | [TICKETING_ENGINE](../05-functional-modules/TICKETING_ENGINE.md), in P08 |
| CROSS_MODULE_INTEGRATION | [INTEGRATION_ARCHITECTURE](../04-architecture/INTEGRATION_ARCHITECTURE.md) and the plan's design rules |
| DATABASE_SCHEMA, API_SPECIFICATION | As for [P004](#documents-named-in-p004) |
| The others | Under the same name |

## P007 section map

P007 describes Phase 06. It arrived while Phase 03 was being built, and asks for every earlier phase to be complete first (§2, §71), so it is planned now in the proposed [PHASE_06_PLAN](../07-development/PHASE_06_PLAN.md) and built after the Phase 05 report is approved. Its last line, "Proceed with Phase 06", is read with that order: nothing of Phase 06 is built before then. Every row without another state is Planned.

| § | Subject | Where it is handled | Note on 2026-12-21 |
|---|---|---|---|
| 1, 71 | Standing instructions | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged stack. An event rule is added to CLAUDE.md |
| 2 | Review of P001 to P006A and hosting | [Plan](../07-development/PHASE_06_PLAN.md#where-the-earlier-phases-stand-p007-2), P06-M1 | P03 in progress (M11 part 2 and M8 left), P04 and P05 not started. API and database hosted in private staging only (D-177, GAP-050) |
| 3 | Objective | [Plan](../07-development/PHASE_06_PLAN.md#objective) | – |
| 4, 5, 6 | Event Book navigation, dashboard, register | P06-M2; calendar in P06-M8 | Views are filters over one table. Figures of later phases say "Not available yet" |
| 7 | References | P06-M2, D-178 | `TE-EVT-YYYY-NNNNNN` from one sequence |
| 8 | Categories | P06-M2, D-245 | Platform list with workspace subcategories; console part added to P04-M4 |
| 9, 16 | Formats and virtual details | P06-M3, D-185 | Meeting links encrypted, never public; no meeting service connected |
| 10 | Event Studio | P06-M3, P06-M5; [steps](../07-development/PHASE_06_PLAN.md#event-studio-p007-10) | Ten steps; Quick shows the required ones; later phases' steps hidden |
| 11 | Basics and safe descriptions | P06-M2, P06-M3, D-183 | Workspace from the address, never from the request body |
| 12 | Times and zones | P06-M3, D-184, D-123 | Backend refuses skipped and repeated times |
| 13 | Agenda and sessions | P06-M3, D-249 | Session capacity enforced from P08 |
| 14 | Recurring events | D-248, FR-EVT-007 | Deferred to P15; model written down |
| 15 | Venues | P06-M3, D-250 | No map service |
| 17, 18, 20, 22 | Capacity, registration, forms, tickets | P06-M3 configuration; P08 enforcement; [table](../07-development/PHASE_06_PLAN.md#capacity-registration-and-commerce-p007-17-18-21-to-23-d-254-d-255) | Form builder and ticket categories in P08 |
| 19 | Attendee identity with events | P06-M7, D-158, [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md) | Agrees with P006; nothing changes in the contract |
| 21, 23 | Commercial model and currency | P06-M3, D-254, D-255 | Only free events published before P09 |
| 24, 25 | Branding and banner data | P06-M5; generator in P07 | Images need storage (D-237, DEP-014) |
| 26 | Visibility | P06-M5, D-247 | Private by access link; invitation lists in P11 |
| 27 | Addresses | P06-M5, D-182 | `/e/{slug}`, old addresses redirect for good |
| 28, 29 | Public page and registration QR | P06-M5, D-244, D-008 | Moved from P07 if D-244 is approved. No registration button until P08 |
| 30 | Preview | P06-M5 | Inside the workspace only |
| 31 | Publishing | P06-M5, D-187 | Checked again when a scheduled time comes |
| 32 | Approval | P06-M5, D-246, D-223 | One approval mechanism with P04-M2 |
| 33 | Event teams | P06-M4, D-181 | Workspace roles given per event |
| 34 | Event 360 | P06-M4 | Tabs show what exists |
| 35, 36, 37 | States and the lifecycle service | P06-M2, P06-M6, D-179, D-180; [table](../07-development/PHASE_06_PLAN.md#states-and-transitions-d-179-d-180-p007-35-to-47) | Live is calculated |
| 38, 39, 40 | Reschedule, postpone, cancel | P06-M6, D-239 | Access kept, as P006 decided |
| 41 to 45 | Completion, cleanup, other events, money | P06-M6, P06-M7, D-253, [contract](../05-functional-modules/ATTENDEE_IDENTITY.md#completion-contract-with-p06-p006-35-42-45) | Never automatic; cleanup per event |
| 46, 47 | Reopening, archiving, deletion | P06-M6, D-251, D-252 | – |
| 48 | Duplication | P06-M6 | Configuration only |
| 49 | Calendar | P06-M8, D-186 | No calendar library, no dragging |
| 50 | Notices | P06-M8 | Email to the team; attendee messages in P08 and P11. Real sending waits for a domain (DEP-009) |
| 51 | Documents | P06-M4 | Storage of P05 |
| 52 | Settings | Event 360, P06-M4 | Platform controls cannot be overridden |
| 53 | Console | P06-M8 | Event details only, never attendee data |
| 54 | Entitlements | P06-M8, every action from P06-M2 | The service of P04-M5 |
| 55 | Permissions | P06-M2; [names](../07-development/PHASE_06_PLAN.md#teams-and-permissions-d-181-p007-33-55) | Adapted to our naming |
| 56 | Tables | [Plan](../07-development/PHASE_06_PLAN.md#data) | Fewer tables: one-to-one settings are columns |
| 57, 58 | API and integration between modules | [Plan](../07-development/PHASE_06_PLAN.md#design-rules); [API_STANDARDS](../04-architecture/API_STANDARDS.md) | Separate public shape |
| 59 | Screens | Every milestone | P02 components; cards below 768px |
| 60 | Abuse prevention | P06-M1 threat model, R-026, R-027 | – |
| 61 | Sequence | [Milestones](../07-development/PHASE_06_PLAN.md#milestones) | Same eight parts |
| 62 to 64 | Test scenarios | P06-A1 to A11 | §64 against PostgreSQL |
| 65 | Regression | CI's five checks | – |
| 66 | Documents | [Below](#documents-named-in-p007) | – |
| 67 | GitHub and Railway | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project) | API and database in private staging; `production` has the web app only (GAP-050) |
| 68 | Scope boundaries | [Plan](../07-development/PHASE_06_PLAN.md#scope) | – |
| 69 | Acceptance criteria | P06-A1 to A14 | – |
| 70 | Completion report and Phase 07 plan | P06-M8 | Then work stops for approval of P07 |

### Documents named in P007

Existing documents are extended. A new one is written with its milestone, when there is something true to say in it.

| P007 name | Here |
|---|---|
| PROMPT_007 | [prompts/P007.md](prompts/P007.md) |
| EVENT_BOOK, EVENT_STUDIO, EVENT_360, EVENT_CATEGORIES, EVENT_SCHEDULING, EVENT_RECURRENCE, VENUE_MANAGEMENT, EVENT_CAPACITY, EVENT_REGISTRATION_CONFIGURATION, EVENT_COMMERCIAL_CONFIGURATION, EVENT_BRANDING, EVENT_TEAM_PERMISSIONS, EVENT_DUPLICATION | [PHASE_06_PLAN](../07-development/PHASE_06_PLAN.md) now; [ORGANIZER_WORKSPACE](../05-functional-modules/ORGANIZER_WORKSPACE.md) as each part is built |
| EVENT_LIFECYCLE, EVENT_COMPLETION_POLICY, EVENT_REOPENING_POLICY, EVENT_ARCHIVING, EVENT_APPROVALS, EVENT_PUBLISHING | The plan's [states and transitions](../07-development/PHASE_06_PLAN.md#states-and-transitions-d-179-d-180-p007-35-to-47), then an ADR in P06-M1 |
| PUBLIC_EVENT_PAGES, PUBLIC_REGISTRATION_QR | [PUBLIC_MARKETPLACE](../05-functional-modules/PUBLIC_MARKETPLACE.md) |
| ATTENDEE_IDENTITY_ARCHITECTURE, EVENT_SCOPED_ACCESS, ATTENDEE_ACCOUNT_CLEANUP, DATA_DELETION_MATRIX | [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md), as for [P006](#documents-named-in-p006) |
| CROSS_MODULE_INTEGRATION | [INTEGRATION_ARCHITECTURE](../04-architecture/INTEGRATION_ARCHITECTURE.md) and the plan's design rules |
| DATABASE_SCHEMA, API_SPECIFICATION, BUG_REGISTER | As for [P004](#documents-named-in-p004); bugs in [BUG_REGISTER](../08-quality-assurance/BUG_REGISTER.md) |
| The others | Under the same name |

## P008 section map

P008 describes Phase 07. It arrived on 2026-12-24, while the Phase 03 report awaited approval, and asks for every earlier phase to be complete first (§2, §83). It is planned now in the proposed [PHASE_07_PLAN](../07-development/PHASE_07_PLAN.md) and built after the Phase 06 report is approved. Its last line, "Proceed with Phase 07", is read with that order: nothing of Phase 07 is built before then. Every row without another state is Planned.

| § | Subject | Where it is handled | Note on 2026-12-24 |
|---|---|---|---|
| 1, 83 | Standing instructions | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged stack. A design rule is added to CLAUDE.md |
| 2 | Review of earlier phases | [Plan](../07-development/PHASE_07_PLAN.md#where-the-earlier-phases-stand-p008-2), P07-M1 | Only tenant isolation and the stack exist; the rest comes from P04 to P06 |
| 3 | Objective | [Plan](../07-development/PHASE_07_PLAN.md#objective) | – |
| 4, 5, 6 | Module menu, dashboard, Event 360 | P07-M2, P07-M3 | Dashboard figures from real records only |
| 7, 8 | Quick Design and automatic drafts | P07-M4, D-260 | No paid AI; drafts never published |
| 9, 10, 11 | Event fields, linked and custom, change detection | P07-M4; [plan](../07-development/PHASE_07_PLAN.md#the-design-document-d-256-p008-19) | Facts stay linked to the event by default |
| 12, 13, 14 | Gallery, categories, styles | P07-M2 | Categories from D-245; styles in the console |
| 15 | Starter library | P07-M2, D-258, GAP-053 | Original work only; the real count is reported |
| 16, 17 | Formats and custom sizes | P07-M2, D-268 | Presets are console data |
| 18, 21 | Editor layout and controls | P07-M3 | Bottom sheets on phones; every drag has buttons too |
| 19 | Design document | P07-M3, D-256 | Replaces the choices-only model of D-128, if approved |
| 20 | Rendering | P07-M1 spike, D-266, GAP-054 | One renderer for editor, preview and export |
| 22 | Type | P07-M3, D-259, GAP-055 | Open-licence fonts served from our site |
| 23 | Text fitting | P07-M3, P07-M5 | Required fields are never hidden |
| 24, 25, 26 | Colour, backgrounds, images | P07-M3 | Artwork colours independent of the app's theme |
| 27, 28 | Brand kits and precedence | P07-M2 | Default kit from P05 branding |
| 29, 30, 31 | Media library, storage, licences | P07-M2, D-237, D-269, DEP-014 | Waits for storage; no SVG uploads |
| 32, 33 | Registration QR | P07-M4 | Every export decoded; credentials never in designs |
| 34, 35, 36 | Speakers, sponsors, logo layout | P07-M5, D-263 | Shared with the agenda (D-249) and P11 partners |
| 37, 38, 39 | Invitations, countdowns, status designs | P07-M5 | Outdated designs marked after a lifecycle change |
| 40, 41 | Multi-format and resize | P07-M4 | Copies, never stretched |
| 42 | Multi-page | P07-M5, D-268 | Within limits |
| 43, 44, 45 | Saving, undo, versions | P07-M3 | Conflicts shown, never overwritten |
| 46, 47, 48 | Lifecycle, approval, publication | P07-M6, D-261 | One artwork reference kept by the event |
| 49, 50, 51, 52 | Exports, print, jobs, history | P07-M7, D-267 | PostgreSQL queue; sRGB only |
| 53, 54 | Sharing and share links | P07-M7, D-265 | No posting to social accounts claimed |
| 55, 56, 57 | Organizer templates, console, versions | P07-M2, P07-M6 | Console of P04 |
| 58, 59, 60 | Entitlements, attribution, usage | P07-M6, D-262, D-264 | Values with the plans in P12 |
| 61 | AI later | Interface only | Nothing built or claimed |
| 62 | Languages | Every milestone | Templates per language; right-to-left text |
| 63 | Permissions | P07-M6; [plan](../07-development/PHASE_07_PLAN.md#permissions-p008-63) | Adapted to our naming |
| 64 | Settings | P07-M6 | Platform rules win |
| 65, 66 | Tables and API | [Plan](../07-development/PHASE_07_PLAN.md#data) | Fewer tables; exports use the job queue |
| 67 | Other modules | [Plan](../07-development/PHASE_07_PLAN.md#design-rules) | Tickets and passes in P08 (D-278) |
| 68 | Event completion | P07-M4 | No design deleted; no attendee data in designs |
| 69 | Security | P07-M1 threat model, R-029, R-030 | – |
| 70, 71 | Performance and phones | Every milestone | Editor loaded only where used |
| 72 | Sequence | [Milestones](../07-development/PHASE_07_PLAN.md#milestones) | Eight parts plus discovery (D-257) |
| 73 to 77 | Test scenarios and regression | P07-A1 to A14 | §74 against PostgreSQL |
| 78 | Documents | [Below](#documents-named-in-p008) | – |
| 79 | GitHub and Railway | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project) | Address left out of the copy in this repository. `production` has the web app only (GAP-050) |
| 80 | Scope boundaries | [Plan](../07-development/PHASE_07_PLAN.md#scope) | – |
| 81 | Acceptance criteria | P07-A1 to A15 | – |
| 82 | Completion report and Phase 08 plan | P07-M9 | Then work stops for approval of P08 |

### Documents named in P008

Existing documents are extended. A new one is written with its milestone, when there is something true to say in it.

| P008 name | Here |
|---|---|
| PROMPT_008 | [prompts/P008.md](prompts/P008.md) |
| DESIGN_STUDIO, DESIGN_EDITOR_ARCHITECTURE, DESIGN_DOCUMENT_SCHEMA, DESIGN_RENDERING_ENGINE, QUICK_DESIGN_ENGINE, AUTOMATIC_DESIGN_GENERATION, EVENT_DATA_BINDINGS, EVENT_BRANDING | [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md) and the [Phase 07 plan](../07-development/PHASE_07_PLAN.md), then ADRs in P07-M1 |
| TEMPLATE_GALLERY, TEMPLATE_MANAGEMENT, TEMPLATE_VERSIONING, BRAND_KITS, MEDIA_LIBRARY | The plan, then [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md) |
| ASSET_STORAGE_ARCHITECTURE, ASSET_LICENSING_POLICY | [SECURITY_ARCHITECTURE](../06-security-and-compliance/SECURITY_ARCHITECTURE.md#file-uploads) and [BRAND_ASSET_REGISTER](../03-brand-and-design/BRAND_ASSET_REGISTER.md) |
| DESIGN_EXPORT_ENGINE, DESIGN_APPROVALS, DESIGN_PUBLICATION, DESIGN_VERSIONING, DESIGN_COMMERCIAL_ENTITLEMENTS, DESIGN_USAGE_METERING | The plan |
| DESIGN_SECURITY, DESIGN_ACCESSIBILITY | [THREAT_MODEL](../06-security-and-compliance/THREAT_MODEL.md), [ACCESSIBILITY](../03-brand-and-design/ACCESSIBILITY.md) |
| PUBLIC_REGISTRATION_QR | [PUBLIC_MARKETPLACE](../05-functional-modules/PUBLIC_MARKETPLACE.md) and [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md#two-kinds-of-qr-code) |
| EVENT_SPEAKER_BRANDING, EVENT_SPONSOR_BRANDING | The plan |
| CROSS_MODULE_INTEGRATION | [INTEGRATION_ARCHITECTURE](../04-architecture/INTEGRATION_ARCHITECTURE.md) and the plan's design rules |
| DATABASE_SCHEMA, API_SPECIFICATION, BUG_REGISTER | As for [P004](#documents-named-in-p004); bugs in [BUG_REGISTER](../08-quality-assurance/BUG_REGISTER.md) |
| The others | Under the same name |

## P009 section map

P009 describes Phase 08. It arrived with P008 and asks for Phase 07 to be complete first (§2, §97). It is planned now in the proposed [PHASE_08_PLAN](../07-development/PHASE_08_PLAN.md) and built after the Phase 07 report is approved. Its last line, "Proceed with Phase 08", is read with that order. Every row without another state is Planned.

| § | Subject | Where it is handled | Note on 2026-12-24 |
|---|---|---|---|
| 1, 97 | Standing instructions | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged stack. A ticket rule is added to CLAUDE.md |
| 2 | Review of earlier phases | [Plan](../07-development/PHASE_08_PLAN.md#where-the-earlier-phases-stand-p009-2), P08-M1 | Nothing of P04 to P07 built yet |
| 3, 4 | Objective and module layout | [Plan](../07-development/PHASE_08_PLAN.md#objective) | Event Book, Attendee Book, Ticket Book, Orders |
| 5 | Registration settings | P08-M2 | Extends P06's settings |
| 6, 7, 8 | Attendee identity, numbers, several events | P05, P08-M3, D-270, [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md) | Identity per tenant, event and number, if D-270 is approved |
| 9 | Completion cleanup | P06 job; P08-M8 | Orders, tickets and audit kept |
| 10 to 15 | Form builder, fields, default form, conditions, versions, templates | P08-M2, D-286 | Registry of field types; no organizer code |
| 16, 17, 18 | Public page, entry channels, journey | P08-M3, GAP-058 | No embeddable widget in P08 |
| 19, 20 | Registration states, approvals | P08-M3, D-271 | P04 approvals engine |
| 21 to 24 | Categories, settings, sales windows, visibility | P08-M4 | Hidden answers like missing |
| 25 to 29 | Inventory, capacity, holds, expiry, late payment | P08-M4, D-272 | Counters guarded by the database |
| 30 | Waitlists | P08-M4, D-271, D-285 | – |
| 31, 32 | Group bookings and holders | P08-M5, D-282 | – |
| 33 to 37 | Attendee Book, register, Attendee 360, assisted and bulk registration | P08-M7, D-276, D-277 | CSV first |
| 38 to 41 | Orders, references, lifecycle, Order 360 | P08-M5, D-274 | Payment states set only by P09 |
| 42, 43 | Prices, currencies, fees, taxes | P08-M5, D-255, D-281, GAP-056 | No figures in code |
| 44, 45 | Promotion codes, complimentary tickets | P08-M5, D-271 | – |
| 46, 47, 48 | Issuance, free tickets, paid preparation | P08-M6 | No payment simulation in production |
| 49 to 53 | Ticket identity, credential, two QR kinds, manual code, states | P08-M6, D-114, D-273, D-008 | – |
| 54, 55, 56 | Ticket design, CR80 pass, pass options | P08-M6, D-278, D-279 | Design Studio renderer |
| 57, 58 | Delivery and attendee portal | P08-M6, [ATTENDEE_PORTAL](../05-functional-modules/ATTENDEE_PORTAL.md), D-240 | No wallet passes claimed |
| 59 to 63 | Resend, reissue, transfer, amendments, cancellations | P08-M7, D-271, D-284 | Refunds recorded as obligations for P09 |
| 64, 65, 66 | Ticket Book, register, Ticket 360 | P08-M7 | Real figures only |
| 67, 68 | Entitlements, virtual access | P08-M6, D-185 | Consumed in P10 |
| 69 | Notifications | P08-M8 | P03 email engine; SMS when D-238 is decided |
| 70 | Settings | P08-M8 | Platform rules win |
| 71 | Console | P08-M8, D-280 | Totals; support access for details |
| 72 | Entitlements | P08-M8 | Downgrades keep tickets |
| 73 | Permissions | P08-M1 map, [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) | Adapted to our naming |
| 74 | Audit | P08-M8 | P03 audit, no secrets |
| 75, 76, 77 | Tables, integrity, API | [Plan](../07-development/PHASE_08_PLAN.md#data) | Constraints carry the invariants |
| 78, 79 | Payment and admission contracts | P08-M8; [plan](../07-development/PHASE_08_PLAN.md#contracts-for-later-phases-p009-78-79) | ADRs in P08-M1 |
| 80 | Reports and exports | P08-M8, D-276 | Escaped against formula injection |
| 81 | Privacy | P08-M8, [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md), C-07, C-11 | No compliance claimed |
| 82 | Security | P08-M1 threat model, R-031, R-032, R-034 | – |
| 83, 84 | Phones and performance | Every milestone | 150 KB budget for the public flow |
| 85 | Sequence | [Milestones](../07-development/PHASE_08_PLAN.md#milestones) | Nine parts; checkpoint after P08-M6 (D-283) |
| 86 to 91 | Test scenarios and regression | P08-A1 to A15 | Concurrency against PostgreSQL |
| 92 | Documents | [Below](#documents-named-in-p009) | – |
| 93 | GitHub and Railway | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project) | Address left out of the copy in this repository |
| 94 | Scope boundaries | [Plan](../07-development/PHASE_08_PLAN.md#scope) | – |
| 95 | Acceptance criteria | P08-A1 to A16 | – |
| 96 | Completion report and Phase 09 plan | P08-M9 | Then work stops for approval of P09 |

### Documents named in P009

| P009 name | Here |
|---|---|
| PROMPT_009 | [prompts/P009.md](prompts/P009.md) |
| REGISTRATION_ENGINE, REGISTRATION_FORM_BUILDER, REGISTRATION_FORM_VERSIONING | The [Phase 08 plan](../07-development/PHASE_08_PLAN.md), then [TICKETING_ENGINE](../05-functional-modules/TICKETING_ENGINE.md) |
| ATTENDEE_IDENTITY, ATTENDEE_RETENTION_POLICY, EVENT_COMPLETION_CLEANUP | [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md) and [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md) |
| ATTENDEE_BOOK, ATTENDEE_360, TICKET_BOOK, TICKET_360 | [ORGANIZER_WORKSPACE](../05-functional-modules/ORGANIZER_WORKSPACE.md) and the plan |
| TICKET_CATEGORY_MANAGEMENT, TICKET_INVENTORY, INVENTORY_CONCURRENCY, INVENTORY_RESERVATIONS, WAITLIST_MANAGEMENT, GROUP_BOOKING, ORDER_MANAGEMENT, ORDER_PRICING, PROMOTIONAL_CODES, COMPLIMENTARY_TICKETS, TICKET_ISSUANCE_ENGINE, TICKET_TRANSFER, TICKET_CANCELLATION | [TICKETING_ENGINE](../05-functional-modules/TICKETING_ENGINE.md) and the plan |
| ADMISSION_CREDENTIAL_ARCHITECTURE, PUBLIC_VS_PRIVATE_QR, MANUAL_ADMISSION_CODE | [TICKETING_ENGINE](../05-functional-modules/TICKETING_ENGINE.md#admission-credentials) and [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md#two-kinds-of-qr-code) |
| DIGITAL_TICKET_DESIGN, ATTENDEE_IDENTIFICATION_CARD | [TICKETING_ENGINE](../05-functional-modules/TICKETING_ENGINE.md#pass) and [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md) |
| ATTENDEE_EVENT_PORTAL | [ATTENDEE_PORTAL](../05-functional-modules/ATTENDEE_PORTAL.md) |
| PAYMENT_INTEGRATION_CONTRACT, ADMISSION_INTEGRATION_CONTRACT | [PAYMENT_INTEGRATIONS](../05-functional-modules/PAYMENT_INTEGRATIONS.md), [ACCESS_CONTROL](../05-functional-modules/ACCESS_CONTROL.md), then ADRs in P08-M1 |
| CROSS_MODULE_INTEGRATION | [INTEGRATION_ARCHITECTURE](../04-architecture/INTEGRATION_ARCHITECTURE.md) |
| DATABASE_SCHEMA, API_SPECIFICATION, BUG_REGISTER | As for [P004](#documents-named-in-p004) |
| The others | Under the same name |

## P006A section map

An audit, not new scope. Results are in the documents that already cover each subject.

| § | Subject | Where the answer is |
|---|---|---|
| 1, 2, 6 | What is deployed, expected services | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project) |
| 3, 4, 5 | Frontend, Rust backend, PostgreSQL | [Audit of 2026-12-20](../09-infrastructure/RAILWAY_DEPLOYMENT.md#audit-of-2026-12-20) |
| 7 | Frontend to database and back | The same audit. Proved by the browser tests and the `container` job, not on Railway |
| 8 | CI/CD | [CI_CD_STRATEGY](../09-infrastructure/CI_CD_STRATEGY.md#what-happens-today) |
| 9 | Production configuration | [Settings](../09-infrastructure/RAILWAY_DEPLOYMENT.md#production-settings) |
| 10 | Progress of prompts 001 to 006 | [PROJECT_STATUS](PROJECT_STATUS.md#what-works-and-where) |
| 11 | Corrections and what needs approval | [Steps](../09-infrastructure/RAILWAY_DEPLOYMENT.md#first-hosted-copy), D-177, GAP-049 to GAP-051, BUG-002 |
| 12 | Documentation | This change. DEPLOYMENT_ARCHITECTURE is [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md), ENVIRONMENT_CONFIGURATION is [ENVIRONMENT_STRATEGY](../09-infrastructure/ENVIRONMENT_STRATEGY.md); DATABASE_SCHEMA and API_SPECIFICATION as for [P004](#documents-named-in-p004) |
| 13 | Completion report | Given in the conversation, from the documents above |

## P010 section map

P010 describes Phase 09. It arrived on 2026-12-28, while Phase 04 was being built, and asks for Phases 04 to 08 to be in place first (§2) and for M-Pesa STK Push in Kenya to come first while staying global (§103). Its last line, "Proceed with Phase 09", is read with that order and with the rule that each phase starts only with the owner's approval. Nothing in it is built. Every row without another state is Planned.

| § | Subject | Where it is handled | Note on 2026-12-28 |
|---|---|---|---|
| 1, 97, 103 | Standing instructions | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged stack |
| 2 | Review of earlier phases | [PROJECT_STATUS](PROJECT_STATUS.md) | P00 to P03 complete; P04 in progress; P05 to P08 planned, not built. The payment contract of P009 is a plan only |
| 3 to 4 | Objective and modules | [PAYMENT_INTEGRATIONS](../05-functional-modules/PAYMENT_INTEGRATIONS.md), [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md) | One register per kind of record, as §4 asks |
| 5 to 8, 74 | Provider adapters, registry, lifecycle, self-service integration, marketplace | PAYMENT_INTEGRATIONS; the integration registry of P04-M4 part 2 (P005 §24, §25) is its platform side | Capabilities declared per provider; sandbox never authorizes live collection |
| 9, 52 to 57 | Collection models and settlements | PAYMENT_INTEGRATIONS; **D-201 is a hard gate** | Model A (organizer's own account) by default; B and C only with a licensed provider and legal advice (D-295) |
| 10 | Country and currency payment configuration | Console Global configuration (markets, currencies, languages: P04-M4) | Payment methods, providers and limits per market are added in P09 |
| 11 to 14 | Event payment settings, checkout, payment intents, lifecycle | PAYMENT_INTEGRATIONS; the order and hold rules of P009 (D-272) | Separate statuses for order, payment, ticket, reconciliation and settlement |
| 15 to 21 | M-Pesa: STK Push, configuration, callbacks, PayBill and Till | PAYMENT_INTEGRATIONS | Needs a Daraja or partner agreement and sandbox credentials (DEP-004, DEP-005). Daraja callbacks are not signed: status queries confirm them |
| 22 to 26 | Cards, banks, wallets | PAYMENT_INTEGRATIONS | Provider-hosted only; no card data on our servers; no PCI DSS claim |
| 27, 28 | Cash and assisted collection | PAYMENT_INTEGRATIONS; P11 for walk-in | Recorded cash is never shown as an electronic payment |
| 29 to 39 | Routing, attempts, verification, allocation, ticket issuance, partial, under, over, duplicate and late payments, exceptions | [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md); TICKETING_ENGINE | Partial payments off by default (§34) |
| 40 to 45 | Reconciliation, imports, ledger, accounts, posting rules | FINANCIAL_INTEGRITY | Accounting treatment needs an accountant before production journals (D-295) |
| 46 to 49 | Platform revenue, fee responsibility, fee engine, tax | [PRICING_STRATEGY](../02-business/PRICING_STRATEGY.md); P04-M5 plans and the calculator | No rates in code; tax needs advice (D-203) |
| 50, 51, 88 | Financial overview, event finance, reports | P12 analytics and finance | Built on ledger records only |
| 58 to 67 | Refunds, cancellations, reversals, disputes | FINANCIAL_INTEGRITY | Approval reuses ADR 0008 |
| 68, 69 | Receipts, numbering | D-274 (random part) | Not a tax invoice |
| 70 to 73 | Payment register, Payment 360, platform financial console, provider health | P04 console patterns | No figure without a source (P005) |
| 75 to 81 | Entitlements, permissions, approvals, webhooks, jobs, notifications, audit | ROLES_AND_PERMISSIONS; the PostgreSQL job queue of P03 | Permission names follow our `area.object.action` form |
| 82 to 85 | Data, invariants, API, security | DATA_DICTIONARY, API_STANDARDS, THREAT_MODEL when built | Logical names, adapted |
| 86, 87 | Regulation and retention | COMPLIANCE_REGISTER, DATA_PRIVACY | No licensed-provider claim |
| 89, 90 | Mobile experience, performance | RESPONSIVE_TEST_MATRIX, QA_STRATEGY | – |
| 91 to 96, 101, 102 | Milestones, tests, acceptance, report | The Phase 09 plan, when written | – |
| 98 | Documentation list | Existing documents are extended rather than duplicated, as §98 itself allows | `PROMPT_010.md` is kept as `prompts/P010.md`, the existing naming |
| 99 | GitHub and Railway | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md) | The Railway address is left out of the public copy. No live payments, refunds or payouts without approval |
| 100 | Out of scope | Unchanged | No custody, wallet, crypto or lending |

### Concept images that came with P010

Four images, kept in the conversation and not in the repository because they show third-party logos and a chat window. They are concepts, not designs to copy, and each says so.

| Image | What it shows | How it is used |
|---|---|---|
| Intended payment ecosystem | Six channels (mobile money, cards, banking, digital wallets, cash, global gateways) feeding one payment orchestration engine (verification, routing, idempotency, reconciliation), which feeds ticket issuance, the financial ledger and settlements. Labelled "Proposed architecture" | The shape of PAYMENT_INTEGRATIONS |
| Automated payment-to-ticket issuance | Order, payment intent, M-Pesa, card or bank, the payment verification engine, then a verified payment (to order and inventory confirmation, then ticket, receipt and ledger) or a payment exception (reconcile, retry or resolve) | The flow FINANCIAL_INTEGRITY and TICKETING_ENGINE follow |
| Secure checkout concept | A phone checkout: event, amount payable, quantity, method choice (M-Pesa, card, bank transfer), a paying number that may differ from the registered one, fee responsibility, total. Labelled as a demonstration that sends nothing | Checkout content. Its KES prices and +254 are the Kenyan example only; the event's market decides (D-221 row in the conflicts) |
| Organizer payment integrations | Integrations → Payment providers: search and provider cards (M-Pesa, Paystack, Flutterwave, Stripe, Pesapal, bank integrations) with Connect, Check eligibility or Request integration. Labelled illustrative | The marketplace of §74. No provider is shown as connected until it is; provider names and logos only with their permission |


## P011 section map

P011 describes Phase 10. It arrived on 2026-12-28, while Phase 04 was being built, and asks for Prompts 001 to 010 to be in place first (§2, §102). Its last line, "Proceed with Phase 10", is read with that order and with the rule that each phase starts only with the owner's approval. Phase 10 depends on tickets (P08), not on payments, so it may come before Phase 09 (roadmap adjustment 7); paid tickets are then refused until P09 verifies payment. Nothing in it is built except the scanner layout of P02-M10. Every row without another state is Planned.

| § | Subject | Where it is handled | Note on 2026-12-28 |
|---|---|---|---|
| 1, 97, 102 | Standing instructions | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged stack |
| 2 | Review of earlier phases | [PROJECT_STATUS](PROJECT_STATUS.md) | P00 to P03 complete; P04 in progress; P05 to P09 planned, not built. Credentials, the ticket service and event completion exist only as plans (P08, P06) |
| 3, 4 | Objective and navigation | [ACCESS_CONTROL](../05-functional-modules/ACCESS_CONTROL.md) | Tabs are added to Event 360, Attendee 360 and Ticket 360 as P06 and P08 build them; one admission register, as §4 asks |
| 5, 6 | Event settings and defaults | ACCESS_CONTROL | Defaults match ours: single entry, no re-entry, offline off. Financial checks, tenancy and audit cannot be switched off |
| 7, 37, 38 | One validation engine; QR and manual flows | ACCESS_CONTROL ("One validation") | Already the design: every method calls one backend service |
| 8, 9 | Credentials; registration QR against admission QR | D-114, D-273; [TICKETING_ENGINE](../05-functional-modules/TICKETING_ENGINE.md); P07 registration QR | A registration QR in the scanner gets the "not a ticket" result, never admission |
| 10, 11 | Pass layout and formats | D-278, D-279; the Design Studio renderer (D-266) | Personal details off by default (D-279). Wallet passes only as a future contract, never shown as working |
| 12 to 14 | Manual code: format, visibility, one entitlement with the QR | D-273, revised by **D-297** | Twelve digits if D-297 is approved; one use consumes both |
| 15 to 18 | Phone, tablet and desktop scanner; camera; handheld scanners | ACCESS_CONTROL, [PWA_STRATEGY](../04-architecture/PWA_STRATEGY.md), [TECHNOLOGY_STACK](../04-architecture/TECHNOLOGY_STACK.md) | `BarcodeDetector` with a ZXing WebAssembly fallback, which needs dependency approval in the Phase 10 plan. Named handheld models only once tested (DEP-008) |
| 19 to 24 | Scanner personnel, onboarding, temporary assignments, roles, register, Personnel 360 | ACCESS_CONTROL ("Devices and agents"); [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) (D-139 already has Admission Supervisor and Scanner Agent) | How scanner staff sign in is **D-301**. No separate login database (§19) |
| 25, 26 | Devices and single-device rules | ACCESS_CONTROL | A browser-held device key, never called a hardware serial number |
| 27 | Geofencing | **D-302** | Off by default; never the only control |
| 28 to 30 | Gates, gate states, gate staff | ACCESS_CONTROL | Not a substitute for venue safety systems (§29) |
| 31 to 34, 44, 45 | Zones, ticket category rules, sessions, multi-day, entitlements, re-entry, check-out | ACCESS_CONTROL; P06 agenda (D-249) | The roadmap put zones and sessions in P11; P011 brings them into P10 (**D-298**). Occupancy is an estimate, never a safety measurement |
| 35, 36, 57 | Atomic single use, idempotency, outcome unknown | [DATABASE_ARCHITECTURE](../04-architecture/DATABASE_ARCHITECTURE.md#concurrency), ACC-1, ACC-2 | Already required; tested against real PostgreSQL |
| 39 | Attendee lookup | ACCESS_CONTROL | Off for scanner agents; never admits on a mobile number alone (P006) |
| 40 to 43 | Result codes and feedback | ACCESS_CONTROL ("Scan results") | Stable codes, words through i18n, never colour alone (ACC-7) |
| 46 to 48 | Group, complimentary and seated tickets | TICKETING_ENGINE (D-282) | No seating inventory in access control |
| 49, 50 | Payment eligibility and refund races | [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md), P09 | Eligibility read inside the admission transaction, with the ticket row locked |
| 51, 52 | Revocation, regeneration, transfer | D-273, D-271 | Regeneration never restores a used entitlement |
| 53 to 56 | Exceptions, corrections, supervisor help, approvals | D-230, revised by **D-299**; [ADR 0008](../adr/0008-approvals-by-a-second-person.md) | No force-admit button; a correction adds a compensating record and never deletes one |
| 58 to 60 | Offline admission and the PWA | D-012, **D-300** | Stays off. Phase 10 writes the assessment only |
| 61 to 67 | Dashboard, live feed, command centre, gate and personnel figures, analytics, capacity | ACCESS_CONTROL; **D-303** for live updates | Every figure from admission records; no queue length or waiting time without data that supports it |
| 68, 69 | Security alerts, notifications | THREAT_MODEL, the P03 email worker | Admission messages to attendees off by default |
| 70 to 73 | Admission register, Admission 360, Attendee and Ticket 360 | ACCESS_CONTROL | No raw credentials in any view or export |
| 74 to 76 | Event completion and attendee cleanup | [PHASE_06_PLAN](../07-development/PHASE_06_PLAN.md), [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md) | Completion is the only trigger, for that event only (P006, P007) |
| 77 | Permissions | ROLES_AND_PERMISSIONS | Mapped to our `area.object.action` form without underscores |
| 78, 79 | Plan limits and the console | P04-M5 entitlements; [PLATFORM_OWNER_CONSOLE](../05-functional-modules/PLATFORM_OWNER_CONSOLE.md) | A lapsed plan never stops admission at a live event (D-226). The console sees totals only (D-280) |
| 80 to 84 | Data, invariants, API, security, audit | DATA_DICTIONARY, API_STANDARDS, [THREAT_MODEL](../06-security-and-compliance/THREAT_MODEL.md) when built | Logical names, adapted |
| 85, 86 | Privacy, accessibility, languages | [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md), [RESPONSIVE_TEST_MATRIX](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md) | No biometrics. No compliance claim without evidence |
| 87 | Performance | [QA_STRATEGY](../08-quality-assurance/QA_STRATEGY.md#performance-targets) | No stadium-scale claim without load test results |
| 88 | Reports and exports | D-276 | CSV first; XLSX and PDF wait for approved libraries (GAP-057) |
| 89 to 96, 100, 101 | Milestones, tests, acceptance, report | The Phase 10 plan, when written | – |
| 97 | Documentation list | Existing documents are extended rather than duplicated, as §97 itself allows | `PROMPT_011.md` is kept as `prompts/P011.md`, the existing naming |
| 98 | GitHub and Railway | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md) | The Railway address is left out of the public copy. Camera access needs HTTPS, which Railway gives |
| 99 | Out of scope | ACCESS_CONTROL | No biometrics, turnstiles, door locks, crowd-safety certification, location tracking or unrestricted offline mode |

### Concept images that came with P011

Nine images, kept in the conversation and not in the repository. They are concepts, not designs to copy. The names in them are sample names, and their figures are synthetic, as the images say.

| Image | What it shows | How it is used |
|---|---|---|
| 04 Mobile scanner | Phone screen: online state, active event, gate, scanner name ("Demo assignment"), admitted and rejected counts, QR and manual code tabs, camera frame. Labelled as a concept with no camera or service | The shape of the scanner screen in ACCESS_CONTROL |
| 05 Digital attendee pass | CR80 card: QR on the left, attendee, event, date, masked mobile number and nationality, access on the right; a manual code hidden behind Reveal | Layout for D-278. Mobile number and nationality stay off by default (D-279); the +254 example is Kenyan only |
| 06 Single-use admission | One ticket, two scanners (QR at gate A, manual code at gate B), one PostgreSQL transaction: one granted, one already admitted, +1 attendee | ACC-1 and the concurrency rule. Its sequential ticket number is an example; references stay random (D-274) |
| 07 Event command centre | Eligible tickets, admitted, not yet admitted, rate, active scanners, rejected attempts, overall bar. Labelled live preview with synthetic data | Dashboard content (§61, §63) |
| 07 continued | Gate activity with admissions, scanners and open state per gate; recent admissions with names, gate and result | Gate monitoring. Names on public screens stay off by default (§63) |
| 09 Gates and zones | A venue with general, VIP and exhibitor zones, four gates, eligible tickets and scanners per gate. Labelled illustrative | Gates and zones in ACCESS_CONTROL (D-298) |
| 10 Temporary attendee lifecycle | One verified number: event A completed (temporary account removed), event B active, event C open to register | Confirms P006 and ATTENDEE_IDENTITY. Its +254 is the Kenyan example only |
| 11 Cross-module flow | Event Book, Attendee Book, Orders and Payments, Ticket Book, Access Control, Live Attendance, Event Completion, Finance and Settlement | The order of phases P06 to P10 and P12 |
| 14 Next milestone (P012) | Phase 11: event workforce, tasks, programmes, incidents, walk-in registration, operational command centre, partners and vendors, event closure | A preview only; recorded against P11 in the roadmap and settled when P012 arrives |

## P012 section map

P012 describes Phase 11. It arrived on 2026-12-29, while Phase 04 was being built, and asks for Prompts 001 to 011 to be in place first (§2, §132). The owner asked for it to follow "right after the current developments", so it is recorded now and built in its turn; its last line, "Proceed with Phase 11", is read with that order and with the rule that each phase starts only with the owner's approval. Phase 11 rests on events (P06), tickets and orders (P08), payments (P09) and admission (P10). None of those exists yet, so nothing in P012 is built. Every row without another state is Planned.

| § | Subject | Where it is handled | Note on 2026-12-29 |
|---|---|---|---|
| 1, 127, 132 | Standing instructions | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged stack |
| 2 | Review of earlier phases | [PROJECT_STATUS](PROJECT_STATUS.md) | P00 to P03 complete; P04 in progress (P04-M5 part 2 merged); P05 to P10 planned, not built. Event schedules, tickets, payments, admission and attendee cleanup exist only as plans |
| 3, 4 | Objective and navigation | [EVENT_OPERATIONS](../05-functional-modules/EVENT_OPERATIONS.md); M09 and M14 in [ORGANIZER_WORKSPACE](../05-functional-modules/ORGANIZER_WORKSPACE.md) | Event 360 tabs are added only where a module is switched on for that event (§4 progressive disclosure) |
| 5, 107 | Operations settings and plan entitlements | EVENT_OPERATIONS; the entitlement service of P04-M5 (D-305) | Each switch reads `Entitlements`, the one service P005 §16 asks for. A lapsed plan never stops admission, incident reporting or access to money owed (D-226) |
| 6, 103 | Operational templates and lessons learned | EVENT_OPERATIONS | Separate from Design Studio templates (P07). Never copy attendees, payments, credentials, assignments or incident details |
| 7 | Operational plan | EVENT_OPERATIONS | Approving it never publishes the event or changes its state (P007 lifecycle) |
| 8 | Departments and teams | EVENT_OPERATIONS | Organizer-defined; no fixed structure |
| 9 to 14, 101 | Workforce, classification, onboarding, temporary access, register, Personnel 360 | **D-308**, **D-309**; [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) | Ordinary accounts with event-scoped assignments, as D-301 recommends for scanner staff. No separate sign-in system (§9) |
| 15, 92 | Personal workforce workspace and mobile use | EVENT_OPERATIONS | A small mobile area that shows only the person's own assignments |
| 16, 17 | Shifts, rosters and scheduling rules | EVENT_OPERATIONS; D-308 for conflicts with other organizers | UTC instants and the event's IANA zone; shifts across midnight. No claim of labour-law compliance (§17) |
| 18, 19 | Workforce attendance | EVENT_OPERATIONS | Separate from attendee admission; never uses a ticket entitlement. Absent only after the shift and grace period end |
| 20 | Geofencing | D-302 | Same rules as scanners: off by default, read only at check-in, never the only control |
| 21 | Staff passes | [ACCESS_CONTROL](../05-functional-modules/ACCESS_CONTROL.md), D-273 | One credential service; each scan names the operation it is for |
| 22 | Compensation records | **D-309** | Recommended for Phase 12, beside the accounting engine. No payroll and no payouts |
| 23 to 29 | Tasks: fields, states, priorities, views, dependencies, collaboration, reminders | EVENT_OPERATIONS | Overdue is derived, never a state (§24). Circular dependencies refused. Drag-and-drop always has a keyboard alternative |
| 30 to 33 | Checklists, readiness engine and scoring, opening approval | **D-312** | Score only over configured applicable items; blockers shown apart from the score; never called a safety certificate |
| 34 to 38, 41 | Programme, views, states, conflicts, run of show, change notices | D-249 (the P06 agenda); EVENT_OPERATIONS | Builds on the one P06 agenda, never a second schedule. Original times kept beside actual ones. Run-of-show cues never reach public pages |
| 39, 40 | Speakers and performers, their portal | EVENT_OPERATIONS; **D-318** | Only approved details are published; contact details never |
| 42 | Session admission | ACCESS_CONTROL, D-298 | Session entitlements come from P10; no entitlement from the attendee register alone |
| 43 to 52 | Partners, sponsors, deliverables, branding, sponsor money, vendors, service orders, vendor portal, exhibitors, booths | **D-318**; M14 (GAP-015) | One organization record per workspace, linked to many events. Sponsor amounts are commitments until a receipt is confirmed. Booths allocated in one transaction |
| 46 | Sponsor branding | [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md), P008 | Sponsor art never covers or crowds a QR code; admission credentials never enter a design |
| 53 to 57 | Resources, allocation, issue and return, states, logistics | EVENT_OPERATIONS | Movements are never deleted; corrections add a compensating movement. No fleet management |
| 58 to 60 | Budgets and expense requests | **D-319**; [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md) | Records only, integer minor units with a currency; stages never summed together; no ledger until P12 |
| 61 to 64, 71 to 75 | Walk-in registration, settings, identity, stock, issuance, immediate admission, printing, complimentary, register | **D-310**; [TICKETING_ENGINE](../05-functional-modules/TICKETING_ENGINE.md); [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md) | A sales channel on the P08 order, not a second ticket store. A number typed by an operator is never marked verified (P006) |
| 65, 66 | On-site payment methods, M-Pesa at the desk | [PAYMENT_INTEGRATIONS](../05-functional-modules/PAYMENT_INTEGRATIONS.md), D-295 | Only configured methods are shown. An STK Push request is never proof of payment |
| 67 to 70 | Cash, desks and cashier sessions, reconciliation, handover | **D-311** | Changes the money rule that only a provider can verify a payment, so it needs the owner's approval. Tick'Events records cash and never holds it |
| 76 to 83 | Incidents, severity, lifecycle, escalation, Incident 360, lost and found, guest assistance | EVENT_OPERATIONS | Coordination only; urgent cases point to venue responders and emergency services first. Medical and security details limited to named roles |
| 84 to 86 | Announcements, audiences, acknowledgements | **D-317** | In-app and email until an SMS provider is approved (DEP-011, DEP-015). "Sent", "delivered" and "acknowledged" stay distinct |
| 87, 28 | Documents and attachments | **D-316**; DEP-014 | Uses the object storage planned for P05. No malware scanning service yet (GAP-062) |
| 88 to 91, 95 | Command centre, views, activity feed, alerts, analytics | EVENT_OPERATIONS; D-303 for live updates | Every figure from records, with a written definition; unconfigured figures say so rather than show zero |
| 93 | Poor connectivity and local drafts | **D-314**; D-012, D-300 | Drafts only for low-risk updates; never payments, tickets, stock or admission |
| 94 | Approvals | [ADR 0008](../adr/0008-approvals-by-a-second-person.md) | One approval service; no self-approval |
| 96, 97 | Feedback, including after attendee cleanup | **D-315** | No account is recreated to collect feedback |
| 98 to 100, 104 | Closure checklist, completion, attendee cleanup, archiving | **D-313**; [PHASE_06_PLAN](../07-development/PHASE_06_PLAN.md), ATTENDEE_IDENTITY | One completion action (P007), the only trigger for cleanup, for that event alone. Money still owed continues after completion |
| 102, 117 | Post-event report and exports | D-276 | CSV first; XLSX and PDF wait for approved libraries (GAP-057) |
| 105, 106 | Permissions and role templates | **D-320**; ROLES_AND_PERMISSIONS | Mapped to our `area.object.action` form without underscores |
| 108 | Platform owner console | [PLATFORM_OWNER_CONSOLE](../05-functional-modules/PLATFORM_OWNER_CONSOLE.md), D-280 | Totals only; no staff changes to a workspace's workforce or money |
| 109 to 112 | Data, invariants, API, audit | DATA_DICTIONARY, API_STANDARDS, DATABASE_ARCHITECTURE | Logical names, adapted; every table carries `tenant_id` with forced policies |
| 113 to 116 | Privacy, security, accessibility, languages, performance | [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md), [RESPONSIVE_TEST_MATRIX](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md), [QA_STRATEGY](../08-quality-assurance/QA_STRATEGY.md#performance-targets) | No biometrics or continuous tracking. No compliance or large-event claim without evidence |
| 118 | Cross-module integration | EVENT_OPERATIONS | Every view reads the same records as its home module |
| 119 to 126, 130, 131 | Milestones, tests, acceptance, report | The Phase 11 plan, when written; **D-307** | Nine milestones as P012 lists them |
| 127 | Documentation list | Existing documents are extended rather than duplicated, as §127 itself allows; one module specification, EVENT_OPERATIONS, instead of some forty files | `PROMPT_012.md` is kept as `prompts/P012.md`, the existing naming |
| 128 | GitHub and Railway | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md) | The Railway address is left out of the public copy |
| 129 | Out of scope | EVENT_OPERATIONS | No payroll, HRMIS, procurement, general ledger, tax filing, payouts, emergency or crowd-safety systems, biometrics or offline money |
| 131 Q | Phase 12 preview | [DEVELOPMENT_ROADMAP](../07-development/DEVELOPMENT_ROADMAP.md) | P12 builds billing on the plans and subscriptions of P04-M5 rather than a second record |

### Concept images that came with P012

Eleven images, kept in the conversation and not in the repository. They are concepts, not designs to copy. Their names are sample names and their figures are synthetic.

| Image | What it shows | How it is used |
|---|---|---|
| Next milestone (P013) | Phase 12: advanced analytics, financial management, accounting engine, organizer settlements, subscription management, SaaS billing, revenue intelligence, financial governance | A preview only; recorded against P12 in the roadmap and settled when P013 arrives |
| 05 Workforce structure | Event manager over operations, guest services and finance supervisors, each with example teams | Departments are organizer-defined (§8); the three columns are an example |
| Personal workforce workspace | Phone screen greeting a sample name: active event, department, hours, checked-in state, counts of tasks, shifts and announcements, quick actions. Labelled illustrative | The shape of the personal workspace (§15) |
| 06 Task board | Assigned, in progress and completed columns with priorities and a completion bar. Labelled as a concept whose rules the backend enforces | Task views (§26); the board also needs a keyboard alternative |
| 07 Event programme | One day of sessions with times, rooms and states (completed, in progress, scheduled). Labelled illustrative; internal cues kept apart | Programme states (§36). Its "EAT" is an example zone; times follow each event's IANA zone |
| Walk-in flow | Attendee, desk, stock, payment, verified payment, ticket, admission, admitted | The order D-310 keeps: payment verified before issue, admission by the P10 engine |
| Walk-in desk | Name, mobile number, three categories, quantity, M-Pesa, card or cash, total, a disabled "Simulate payment initiation". Labelled demonstration only | The desk screen (§61). Its +254 and KES are Kenyan examples only; only configured methods appear |
| 09 Cashier reconciliation | Opening float, cash sales, refunds and handovers giving expected cash; counted cash and a shortage | Arithmetic for D-311: 5,000 + 78,500 − 2,500 − 50,000 = 31,000 expected; 30,500 counted; 500 short. The KES example is not a default |
| 10 Event readiness | Ten weighted items totalling 100, two incomplete; 80 % with one critical blocker; opening blocked. Labelled not a safety assessment | Scoring and blockers for D-312 |
| 11 Event completion | One completion action, then admissions closed, sales stopped, scanner and workforce access ended, temporary attendee accounts removed, reporting finalized; refunds, settlements, vendor payments and history preserved; then review and archiving | The completion order for D-313 |
| Operations command centre | Readiness, admitted, workforce on duty, tasks, walk-ins, incidents, vendors, punctuality, department readiness bars | Command centre content (§88). Each figure needs a written definition before it is shown |
