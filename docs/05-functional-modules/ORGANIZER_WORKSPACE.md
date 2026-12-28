# Organizer workspace

**Status:** Outline. Module list Approved; details Proposed unless a source is cited. Nothing is implemented.

## Navigation

Twenty modules are too many for a flat menu. Proposed groups, from P003 §13 (they replace the earlier nine groups; the scope is unchanged):

| Group | Modules |
|---|---|
| Overview | M01 Dashboard |
| Events | M02 Event Book, M03 Event Studio, M04 Design Studio |
| Ticketing & Attendees | M05 Ticket Book, M06 Attendee Book, M07 Orders |
| Event Operations | M08 Access Control, M09 Event Operations, M14 Partners & Sponsors |
| Growth & Engagement | M12 Marketing, M13 Communications |
| Finance & Intelligence | M10 Payments, M11 Finance, M15 Reports & Analytics |
| Administration | M16 Integrations, M17 Users & Access, M18 Settings, M19 Subscription & Billing, M20 Help Centre |

Menus use the module ids as stable identifiers, so wording and grouping can change without breaking links, tests or permissions. Each item can name the permission the backend checks.

**Shell (P02-M10, layout only):** a desktop sidebar that collapses to an icon rail and remembers the choice; the workspace name in the header; breadcrumbs, page title and an actions area on each page; a quiet "Powered by Tick'Events" line. Places for the workspace switcher, search, notifications and profile are reserved and appear only in developer previews until they work.

Users see only modules they have permission to use. Modules that are not built yet do not appear as dead links. The workspace name is always visible. Mobile navigation is described in [RESPONSIVE_DESIGN](../03-brand-and-design/RESPONSIVE_DESIGN.md#layout).

## M01 Dashboard

**Purpose:** a quick view of the business. Shows active events, tickets issued, gross ticket sales, checked-in count, pending settlements, unique attendees, sales trend and ticket distribution (IMG-02).

**Rules to define:** the exact meaning of each figure; how events in different currencies are shown without adding them; the timezone of the reporting day; whether "unique attendees" counts by email, phone or person. New workspaces see setup steps rather than zeros.

## M02 Event Book

**Purpose:** master register of the tenant's events (IMG-05). Search, status filters with counts, tickets issued against capacity, and a create action. P007 details it for Phase 06: dashboard, register, saved views, calendar, Event 360, team grants and the lifecycle, in the proposed [Phase 06 plan](../07-development/PHASE_06_PLAN.md).

**Event 360 tabs:** Overview, Attendees, Tickets, Orders, Payments, Check-ins, Teams, Gates, Marketing, Communications, Reports, Settings, Audit Trail. Tabs appear as their modules are delivered. P007 §34 proposes thirteen tabs, which the [plan](../07-development/PHASE_06_PLAN.md#event-book-and-event-360-p007-4-to-6-34-49) follows; the modules of later phases add theirs.

**States:** see [DATA_DICTIONARY](../04-architecture/DATA_DICTIONARY.md#states-proposed), D-212 and, for P007, D-179 with its [transitions](../07-development/PHASE_06_PLAN.md#states-and-transitions-d-179-d-180-p007-35-to-47).

**Rules to define:** who approves events in Pending Approval, the tenant or SyncScore (D-223, detailed in D-246); what ticket holders are told on postponement or cancellation (GAP-052); which fields lock after the first sale.

## M03 Event Studio

**Purpose:** guided creation and configuration, described by the source as one of the strongest selling points (IMG-06).

| Step | Advanced Event | Quick Event |
|---|---|---|
| 1 | Event basics: name, category, description, organizer, type | Basics |
| 2 | Date and location: country, timezone, venue, dates, physical or virtual | Location |
| 3 | Ticket configuration: categories, prices, capacity, discounts, admission rules | Tickets |
| 4 | Registration form: standard and custom fields | Default form |
| 5 | Branding and design: logo, banner, fonts, colours, ticket layout | Branding |
| 6 | Payments and policies: currency, channels, refunds, terms | Workspace defaults |
| 7 | Access and event team: scanners, supervisors, gates, permissions | Default gate |
| 8 | Preview and publish: validation, links, QR codes | Preview |

The sources show both an eight-step and a five-step flow. They fit the Advanced and Quick modes, and this mapping is Proposed. Both use the same event record.

**Rules:** autosave reports its real state (saving, saved, failed); steps can be visited in any order; publishing validates everything again in the backend; changes to a published event are versioned.

**Build order:** steps 3, 4, 6 and 7 depend on later phases. Phase 06 delivers steps 1, 2 and 8 and a framework where later steps attach. Unfinished steps stay hidden.

**P007 (proposed):** ten steps on the same record, replacing the eight above: basics; date, time and agenda; format and venue; capacity; registration settings; tickets and commerce (model and currency only); branding; team; visibility and publishing; review. Quick creation shows the required steps only. Details in the [plan](../07-development/PHASE_06_PLAN.md#event-studio-p007-10).

## M04 Design Studio

**Purpose:** banners, tickets, badges and branding without design skills. MVP: choose a template, set logo, colours, banner and an approved font, and preview the event page and pass. Later: free-form poster and badge editing.

**Rules:** designs cannot move, cover or shrink the admission QR code below a readable size. Contrast is checked. Design patterns, surfaces and sizes are in [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md). Uploads follow the [file rules](../06-security-and-compliance/SECURITY_ARCHITECTURE.md#file-uploads).

## M05 Ticket Book

**Purpose:** every ticket issued. Columns: ticket number, attendee, category, amount, payment, admission (IMG-14). The full record adds order and event references, purchaser, registration and issue dates, payment reference, sales channel, discount, fees, gate, admission time, scanning agent, transfer history and validity.

**Actions:** resend pass, reassign attendee, void, issue complimentary ticket, export. Voiding and complimentary issue are audited. Rules are in [TICKETING_ENGINE](TICKETING_ENGINE.md).

## M06 Attendee Book

**Purpose:** attendee records and event history within one tenant. Organizers never see a person's activity with other tenants. Supports search, correction, export and data requests. Duplicate merging needs a rule (D-224).

## M07 Orders

**Purpose:** purchases and reservations: buyer, items, totals, payment attempts, tickets and timeline. Staff can create orders for offline or complimentary sales if permitted. Whether cash sales are supported is open (D-225).

## M08 Access Control

Specified in [ACCESS_CONTROL](ACCESS_CONTROL.md).

## M09 Event Operations

**Purpose:** gates, sessions, teams and schedules. Gate teams arrive with access control in P10. Programme, session capacity, staff rosters, tasks and incident notes follow in P11, as P012 widens them: see [EVENT_OPERATIONS](EVENT_OPERATIONS.md).

## M10 Payments

**Purpose:** collections and verification. Shows each attempt, its provider reference, state and exceptions. Nobody can mark a payment successful by hand without a permitted, audited and second-approved exception process. See [PAYMENT_INTEGRATIONS](PAYMENT_INTEGRATIONS.md).

## M11 Finance

**Purpose:** reconciliation, settlements and event expenses. See [FINANCIAL_INTEGRITY](FINANCIAL_INTEGRITY.md). Expenses and profitability arrive in P12.

## M12 Marketing

**Purpose:** campaigns, promotion codes, referral links and source tracking. Needs a consent record before any marketing message. Promotion rules must cover limits, stacking and effect on fees.

## M13 Communications

**Purpose:** email, SMS and WhatsApp. Transactional messages such as passes are separate from marketing and cannot be switched off by a marketing opt-out. Templates are per tenant and language. Delivery state is recorded. Transactional email is needed from P03 (D-116).

## M14 Partners & Sponsors

**Purpose:** sponsors, exhibitors and vendors, with the partner portal. Known topics are packages, deliverables, booths, passes and leads. Detailed requirements are missing (GAP-015). Lead capture involves sharing attendee data, so it needs explicit consent. P012 adds sponsors, vendors, exhibitors, booths and their portals: see [EVENT_OPERATIONS](EVENT_OPERATIONS.md) and D-318.

## M15 Reports & Analytics

**Purpose:** operational and financial reports. Each figure has one definition shared with the dashboard. Financial reports read from the ledger. Exports respect permissions and are audited when they contain personal data. Spreadsheet exports neutralize cells that begin with formula characters.

## M16 Integrations

**Purpose:** connect payment, messaging and other services. Shows state, last success and a test action. Stored credentials are never shown again. See [INTEGRATION_ARCHITECTURE](../04-architecture/INTEGRATION_ARCHITECTURE.md).

## M17 Users & Access

**Purpose:** invitations, roles, permissions, sessions and activity. See [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md). A workspace always has at least one owner.

## M18 Settings

**Purpose:** workspace profile, country, currency, timezone, branding, default policies, notifications and data requests. Changing defaults never alters existing events or orders.

## M19 Subscription & Billing

**Purpose:** plan, usage, invoices and payment method for SyncScore's own charges. Kept separate from ticket money. A failed subscription payment must not disable admission at an event in progress (Proposed, D-226).

## M20 Help Centre

**Purpose:** searchable guides, setup checklists and contact options. Gate-day help must work on a phone and be findable within seconds.
