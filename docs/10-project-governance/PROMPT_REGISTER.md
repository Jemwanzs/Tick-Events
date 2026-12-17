# Development prompt register

**Status:** Current on 2026-12-17.

Each main development prompt from the product owner gets the next sequential reference. Its sections are cited as P00n §n throughout the documents. Requirements taken from a prompt are in [PRODUCT_REQUIREMENTS](../01-product/PRODUCT_REQUIREMENTS.md) and traced in [REQUIREMENTS_TRACEABILITY](REQUIREMENTS_TRACEABILITY.md). Conflicts between prompts are settled in the [decision log](DECISION_LOG.md#conflicts-found-in-source-material).

| Ref | Title | Received | Phase | Status |
|---|---|---|---|---|
| P001 | Project planning and initialization | 2026-12-12 | P00, and the baseline for all phases | Complete: Phase 00 approved (D-015) |
| P002 | Full-stack foundation, brand foundation and deployment preparation | 2026-12-13 | P01 | Complete: Phase 01 approved (D-018) |
| P003 | Brand identity, responsive design system and application experience foundation | 2026-12-14 | P02 | Built; approved (D-027). Extends the approved [Phase 02 plan](../07-development/PHASE_02_PLAN.md) (D-024) |
| P004 | Authentication, multi-tenancy, identity management and security | 2026-12-17 | P03 | In progress. Extends the approved [Phase 03 plan](../07-development/PHASE_03_PLAN.md#amendment-development-prompt-004) (D-030). [Full text](prompts/P004.md) |
| P005 | Platform owner console, global administration and SaaS governance | 2026-12-17 | P04 | Planned in the approved [Phase 04 plan](../07-development/PHASE_04_PLAN.md) (D-031, D-032). Starts after Phase 03. [Full text](prompts/P005.md) |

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
| 15 | Session management | P03-M4; "all sessions" in P03-M6; screen in P03-M7 | Merged without place (D-135). Ending a member's sessions as an administrator: P03-M9 |
| 16 | Devices and security preferences | P03-M6; workspace policies later | Planned (D-144). Device-only access and session limits per workspace are prepared, not built |
| 17 | Two-step sign-in | P03-M6; enforced per workspace in P03-M9, for staff in P03-M10 | Planned |
| 18 | Membership and its history | P03-M9 | Active and ended merged; the other states planned |
| 19 | Workspace switcher | API in P03-M5; screen in P03-M11 | Planned |
| 20 | Roles, custom roles | P03-M5, D-138 | Planned |
| 21 | Nine role templates | P03-M5, D-139 | Eight match the approved roles (D-028); one differs |
| 22 | Permission names | P03-M5 | Planned. Names for later modules are reserved in the documents, not in code |
| 23 | Roles and permissions screen | P03-M11 | Planned |
| 24 | Invitations | P03-M9 (moved from P05, D-141) | Planned |
| 25 | User register | API in P03-M9; screen in P03-M11 (moved from P05, D-141) | Planned |
| 26 | Platform owner boundary | P03-M10 (moved from P04, D-141), D-140 | Planned. The console itself stays in P04 |
| 27 | Ownership protection | P03-M9 | Planned. Approval by a second person for staff changes: P03-M10 |
| 28 | Temporary event personnel | P03-M5 gives role grants an end time; events and gates in P06 and P10 | Planned; no event tables |
| 29 | Attendee identity | [ATTENDEE_PORTAL](../05-functional-modules/ATTENDEE_PORTAL.md#getting-in), D-229 | Documented; built in P08 |
| 30 | My Account | P03-M6 (API), P03-M7 (screens) | Planned. Photo waits for file storage in P05; notification preferences wait for optional messages |
| 31 | Global readiness | [GLOBALIZATION](../04-architecture/GLOBALIZATION.md) | Holds so far; language, time zone and country settings in P03-M6 |
| 32 | Transactional email | P03-M3; templates in P03-M6 | Merged with plain text, retries and one delivery per message. HTML versions planned. Real sending waits for a domain (DEP-009) |
| 33 | Security notifications | P03-M4 (password); P03-M6 and M9 (the rest) | First one merged |
| 34 | Audit trail | P03-M2; each action adds its own | Merged. Failed sign-ins and outcome: D-145 |
| 35 | Security centre | P03-M11 for a workspace; staff view in P04 | Planned; real figures only |
| 36 | Authorization in the API | P03-M4 (signed in), P03-M5 (membership, permission, resource) | First half merged |
| 37 | Abuse prevention | P03-M4; invitations in P03-M9 | Merged for accounts. Trusting the host's address header: GAP-036 |
| 38 | Privacy | [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md), D-203, D-215 | Documented; needs legal advice. No compliance is claimed |
| 39 | Mobile-first screens | P03-M7, P03-M11 | Planned, with the P02 components |
| 40 | Sequence | Amended plan | Mapped to our milestones |
| 41 | Test scenarios | [SECURITY_TEST_PLAN](../08-quality-assurance/SECURITY_TEST_PLAN.md#p004-scenarios) | Each has a milestone |
| 42 | Regression | CI's five checks on every pull request | Running |
| 43 | Documents | [Where each one lives](#documents-named-in-p004) | Existing documents are extended, not copied |
| 44 | Scope boundaries | Amended plan | Same as our own exclusions |
| 45 | Acceptance criteria | P03-A1 to A8, plus P03-A9 to A14 | Planned |
| 46 | Git and release | D-020 | Unchanged. One pull request for each milestone |
| 47 | Completion report | P03-M8 | Planned; then work stops for approval of P04 |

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
