# Development prompt register

**Status:** Current on 2026-12-21.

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
| 9 | Registration | P03-M4; form in P03-M7 | Merged. First and last name: D-137. Terms: GAP-040 |
| 10 | Email verification | P03-M4; changing an address in P03-M6 | Merged except the change of address |
| 11 | Sign-in | P03-M4; screen in P03-M7 | Merged. Remember me: D-143 |
| 12 | Passwords | P03-M4; P03-M6 | Merged, with a minimum of 12. P004 asks for 15: D-136. Upgrading old hashes: P03-M6 |
| 13 | Password recovery | P03-M4 | Merged in full |
| 14 | Session architecture | ADR 0006, P03-M4 | Merged in full |
| 15 | Session management | P03-M4; "all sessions" in P03-M6; screen in P03-M7 | Merged without place (D-135). An administrator signs a member out of their workspace only: P03-M9, Implemented (D-172) |
| 16 | Devices and security preferences | P03-M6; workspace policies later | Planned (D-144). Device-only access and session limits per workspace are prepared, not built |
| 17 | Two-step sign-in | P03-M6; enforced per workspace in P03-M9, for staff in P03-M10 | Merged for accounts and workspaces (D-171), Implemented for staff |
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
| 45 | Acceptance criteria | P03-A1 to A8, plus P03-A9 to A14 | [Report](../07-development/PHASE_03_REPORT.md#acceptance-criteria): all met except P03-A8, which waits for the owner's sign-off |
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
| 11 | Verification | P04-M6 | Organizers send documents in P05. Not a regulatory approval |
| 12 | People register | P04-M3 | No signing in as a customer: D-217 |
| 13 | Platform administrators | P03-M10, P04-M2 | Eighth role, Compliance: D-146 |
| 14 | Plans and pricing | P04-M5 | – |
| 15 | Example prices | [PRICING_STRATEGY](../02-business/PRICING_STRATEGY.md) | Kenyan figures match ours; international ones added. Not approved prices (D-202) |
| 16 | Entitlements | P04-M5, D-150 | – |
| 17 | Feature flags | P04-M5, D-150 | – |
| 18 | Subscriptions | P04-M5 records; charging in P12 | – |
| 19 | Discounts | P04-M5 | Promotion codes for tickets stay in P11 |
| 20 | Billing and revenue | [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md) | Contracts only. Ticket money is not SyncScore revenue |
| 21 | Markets | P04-M4 | – |
| 22 | Currencies | P04-M4 | Decimal places already handled in `money.rs` |
| 23 | Languages | P04-M4 | Catalogues since P02-M8. English only; right-to-left not checked |
| 24 | Integration registry | P04-M4 | No provider connections; they come with P09 and P11 |
| 25 | Integration secrets | P04-M4 | Encrypted, never returned |
| 26 | Events overview | P06 | Described only; no event tables |
| 27 | Support centre | P04-M7 | Attachments with file storage in P05 |
| 28 | Support access | D-217 | Deferred: no access to customer workspaces in P04 |
| 29 | Communications | P04-M7 | Inside the product. Email waits for a domain |
| 30 | Banners | P04-M7 | – |
| 31 | Brand and templates | P04-M7 | Approved logo unchanged; light version missing (GAP-001) |
| 32 | Legal documents | P04-M6 | The tool, not the texts (GAP-040) |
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
| 8 | Organizer types | P05-M2, D-164 | Configured in the console; an addition to P04-M6 |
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
