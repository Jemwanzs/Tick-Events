# Product requirements

**Status:** Baseline. Requirements come from the cited source. The Release column is Proposed (D-204). Phases refer to the [roadmap](../07-development/DEVELOPMENT_ROADMAP.md). Evidence is tracked in [REQUIREMENTS_TRACEABILITY](../10-project-governance/REQUIREMENTS_TRACEABILITY.md), which also lists the sources.

IDs are permanent. Withdrawn requirements are marked, not deleted or renumbered.

## Functional

| ID | Requirement | Release | Phase | Source |
|---|---|---|---|---|
| FR-ONB-001 | Organizers register and verify themselves without staff help | MVP | P05 | P001 §10 |
| FR-ONB-002 | Workspaces support individuals, businesses, institutions and agencies | MVP | P05 | P001 §10 |
| FR-ONB-003 | Organizers configure country, currency, timezone and branding | MVP | P05 | P001 §10 |
| FR-ONB-004 | Organizers connect supported payment services themselves | MVP | P09 | P001 §10 |
| FR-ONB-005 | Agencies manage several client workspaces with separate branding, permissions and finances | Post-MVP | P15 | P001 §10 |
| FR-ONB-006 | Onboarding is a wizard whose progress is saved and can be resumed on any device | MVP | P05 | P006 §7 |
| FR-ONB-007 | Organizer types and what each must provide are configured in the console, not in code | MVP | P05 | P006 §8, §9 |
| FR-ONB-008 | An organizer chooses a published plan version, which stays recorded; nothing is charged | MVP | P05 | P006 §11 |
| FR-ONB-009 | Verification documents are uploaded privately and reviewed through the console's queue | MVP | P05 | P006 §12 to §14 |
| FR-ONB-010 | Workspaces have an address, their own branding and preferences | MVP | P05 | P006 §16 to §18 |
| FR-ONB-011 | An onboarding checklist and an activation evaluation, apart from the workspace state | MVP | P05 | P006 §21 to §23 |
| FR-USR-001 | Workspace owners invite members and assign roles | MVP | P03 | P001 §9, P004 §24 |
| FR-EVT-001 | Quick and Advanced creation use one event engine | MVP | P06 | P001 §10 |
| FR-EVT-002 | Creation is guided and saves automatically | MVP | P06 | IMG-06 |
| FR-EVT-003 | Events can be free, paid or mixed | MVP | P06 | P001 §10 |
| FR-EVT-004 | Events can be public or private | MVP | P06 | P001 §10 |
| FR-EVT-005 | Events can be invitation-only or approval-based | Post-MVP | P11 | P001 §10 |
| FR-EVT-006 | Events can run over several days | MVP | P06 | P001 §10 |
| FR-EVT-007 | Events can recur | Post-MVP | P15 | P001 §10 |
| FR-EVT-008 | Events can be physical, virtual or hybrid | MVP | P06 | P001 §10 |
| FR-EVT-009 | Events follow a controlled lifecycle with recorded transitions | MVP | P06 | IMG-05 |
| FR-EVT-010 | Event Book lists, searches and filters all tenant events | MVP | P06 | IMG-05 |
| FR-EVT-011 | Event 360 shows everything about one event in tabs | MVP | P06 | IMG-05 |
| FR-EVT-012 | Category templates preload fields, tickets and workflow | MVP | P06 | IMG-01 |
| FR-EVT-013 | Publishing is blocked until required configuration is valid | MVP | P06 | IMG-06 |
| FR-EVT-014 | Each event has a fixed identifier and a readable reference that is never reused | MVP | P06 | P007 §7 |
| FR-EVT-015 | Categories are kept by the platform; organizers add subcategories | MVP | P06 | P007 §8 |
| FR-EVT-016 | Events have an agenda of sessions inside their own times and zone | MVP | P06 | P007 §12, §13 |
| FR-EVT-017 | Organizers keep reusable venues with rooms | MVP | P06 | P007 §15 |
| FR-EVT-018 | Private virtual meeting details never appear in a public answer | MVP | P06 | P007 §9, §16 |
| FR-EVT-019 | Capacity, registration and commercial settings are configured per event and checked by the backend | MVP | P06 | P007 §17, §18, §21, §23 |
| FR-EVT-020 | A person can be given rights on one event without reaching the others | MVP | P06 | P007 §33 |
| FR-EVT-021 | A workspace can require approval before publishing, never by the submitter | MVP | P06 | P007 §32 |
| FR-EVT-022 | Published events have a stable public page and a registration QR that only opens it | MVP | P06 | P007 §27 to §29 |
| FR-EVT-023 | The team previews an event without making it public | MVP | P06 | P007 §30 |
| FR-EVT-024 | A scheduled publication checks every prerequisite again when it runs | MVP | P06 | P007 §31 |
| FR-EVT-025 | Rescheduling, postponing, cancelling, completing, reopening and archiving are separate recorded actions | MVP | P06 | P007 §36 to §47 |
| FR-EVT-026 | Duplicating an event copies its configuration and nothing about attendees, approvals or history | MVP | P06 | P007 §48 |
| FR-EVT-027 | The Event Book has month, week, day and agenda calendar views | MVP | P06 | P007 §49 |
| FR-EVT-028 | Event documents are private unless marked public | MVP | P06 | P007 §51 |
| FR-EVT-029 | Platform staff see event details and can restrict an event with a reason, without attendee data | MVP | P06 | P007 §53 |
| FR-EVT-030 | Event actions respect the plan's entitlements, enforced by the backend | MVP | P06 | P007 §54 |
| FR-REG-001 | Registration forms support standard and custom fields | MVP | P08 | P001 §10 |
| FR-REG-002 | Each published event has a stable public registration link | MVP | P07 | P001 §10 |
| FR-REG-003 | The registration link has a downloadable QR code, distinct from admission QR codes | MVP | P07 | P001 §10 |
| FR-DSN-001 | Organizers set event branding without changing platform identity | MVP | P07 | P001 §8 |
| FR-DSN-002 | Organizers customize pass appearance without affecting ticket security | MVP | P08 | IMG-18 |
| FR-MKT-001 | The public can discover and search public events | MVP | P07 | P001 §6 |
| FR-MKT-002 | Private events never appear in listings, search or sitemaps | MVP | P07 | P001 §10 |
| FR-TKT-001 | Organizers define category name, price, currency, quantity, description, benefits, availability and visual identifier | MVP | P08 | P001 §10 |
| FR-TKT-002 | No ticket category names are hardcoded | MVP | P08 | P001 §10 |
| FR-TKT-003 | Sales never exceed capacity, including under concurrent purchase | MVP | P08 | IMG-08; concurrency Proposed |
| FR-TKT-004 | One order can hold several tickets for different attendees | MVP | P08 | P001 §10 |
| FR-TKT-005 | Orders, payments, tickets, attendees and admissions are separate records | MVP | P08 | P001 §10 |
| FR-TKT-006 | Tickets can be transferred with history | Post-MVP | P15 | IMG-14 |
| FR-PAS-001 | A pass is generated after registration and any payment verification | MVP | P08 | P001 §10 |
| FR-PAS-002 | The default pass uses the CR80 proportions, 85.60 × 53.98 mm | MVP | P08 | P001 §10 |
| FR-PAS-003 | Fields shown on the pass are configurable; mobile number is masked by default | MVP | P08 | P001 §10 |
| FR-PAS-004 | A manual admission code is available, hidden by default and revealed securely | MVP | P08 | P001 §10 |
| FR-ATT-001 | Attendees view and manage their own tickets | MVP | P08 | P001 §6 |
| FR-ATT-002 | Attendees sign in to one event with a mobile number and a one-time code; no password, email or permanent account | MVP | P05, P06 | P006 §24 to §27 |
| FR-ATT-003 | One mobile number can take part in any number of events at once | MVP | P06 | P006 §28, §30 |
| FR-ATT-004 | Completing an event ends its attendee access, and deletes temporary identities that no other event needs | MVP | P06 | P006 §35 to §37 |
| FR-ACC-001 | Scanning uses a phone camera in the browser | MVP | P10 | IMG-09 |
| FR-ACC-002 | Every scan returns one defined result and action | MVP | P10 | IMG-11 |
| FR-ACC-003 | Gates are configurable and tickets can be restricted to them | MVP | P10 | P001 §10 |
| FR-ACC-004 | Zones and sessions have their own entitlements | Post-MVP | P11 | P001 §10 |
| FR-ACC-005 | Re-entry follows organizer rules | MVP | P10 | P001 §10 |
| FR-ACC-006 | Scanning agents are restricted to assigned events and gates, and devices are tracked | MVP | P10 | P001 §10 |
| FR-ACC-007 | Supervisor overrides need a reason and are audited | MVP | P10 | P001 §10 |
| FR-ACC-008 | Offline admission exists only if separately approved | Future | P15 | P001 §10 |
| FR-OPS-001 | Organizers manage event teams, schedules and sessions | Post-MVP | P11 | P001 §9 |
| FR-COM-001 | Transactional email covers verification, orders and passes | MVP | P03, P08 | P001 §9, D-116 |
| FR-COM-002 | SMS and WhatsApp are supported | Post-MVP | P11 | IMG-03 |
| FR-PRM-001 | Organizers run promotions, campaigns and referrals | Post-MVP | P11 | IMG-03 |
| FR-PAR-001 | Sponsors, exhibitors and vendors are managed and have a portal | Post-MVP | P11 | P001 §6 |
| FR-RPT-001 | The dashboard shows events, tickets, sales, check-ins and settlements | MVP | P12 | IMG-02 |
| FR-RPT-002 | Registers can be exported, subject to permission | MVP | P08 | P001 §9, IMG-14 |
| FR-ADM-001 | A separate console manages tenants, plans, configuration and payment exceptions | MVP | P04 | P001 §10 |
| FR-ADM-002 | Platform staff access to attendee data is restricted, justified and audited | MVP | P04 | P001 §10 |
| FR-ADM-003 | Sensitive staff actions need approval by a second person | MVP | P04 | P005 §36 |
| FR-ADM-004 | SyncScore creates, restricts, suspends and restores workspaces, with a reason and history | MVP | P04 | P005 §7 to §10 |
| FR-ADM-005 | Markets, currencies and languages are opened by configuration | MVP | P04 | P005 §21 to §23 |
| FR-ADM-006 | One check decides access to a feature from state, market, flag, plan and permission | MVP | P04 | P005 §16, §17 |
| FR-ADM-007 | Organizers are verified through a review queue with recorded decisions | MVP | P04 | P005 §11 |
| FR-ADM-008 | Customers get support through cases; internal notes stay internal | MVP | P04 | P005 §27 |
| FR-ADM-009 | Notices and banners reach only their audience and end on time | MVP | P04 | P005 §29, §30 |
| FR-ADM-010 | Legal documents have versions, and acceptance is recorded | MVP | P04 | P005 §32 |
| FR-BIL-001 | Plans, prices, discounts, trials and fee rules are configurable by market | MVP for fee rules | P04 settings, P09, P12 | P001 §13, P005 §14 |

## Financial

| ID | Requirement | Release | Phase | Source |
|---|---|---|---|---|
| FIN-001 | Payment providers sit behind a provider-independent interface | MVP | P09 | P001 §10 |
| FIN-002 | Only verified backend evidence marks a payment successful | MVP | P09 | P001 §10 |
| FIN-003 | Callbacks are securely verified and processed idempotently | MVP | P09 | P001 §10 |
| FIN-004 | Monetary values use integer minor units or exact decimals, never binary floating point | MVP | P01 | P001 §13 |
| FIN-005 | Ticket proceeds, platform revenue, provider fees, taxes, refunds and settlements are recorded separately | MVP | P09 | P001 §13 |
| FIN-006 | Refunds are controlled, traceable and cannot exceed the amount paid | MVP | P09 | P001 §10 |
| FIN-007 | Platform records are reconciled with provider records, and exceptions are tracked to resolution | MVP | P09 | P001 §10 |
| FIN-008 | Commercial rates are versioned configuration; past orders keep the rates they were sold under | MVP | P09 | P001 §13 |
| FIN-009 | Funds flow only through arrangements confirmed as lawful | MVP | P09 | P001 §10 |

## Security and privacy

| ID | Requirement | Release | Phase | Source |
|---|---|---|---|---|
| SEC-001 | Tenant isolation is enforced in the backend and the database | MVP | P03 | P001 §12 |
| SEC-002 | Authorization is checked in the backend for every request | MVP | P03 | P001 §12 |
| SEC-003 | Passwords are stored with a modern memory-hard hash | MVP | P03 | P001 §12 |
| SEC-004 | Multi-factor authentication is available, and mandatory for platform staff | MVP | P03 | P001 §12; mandatory scope Proposed |
| SEC-005 | Sessions can be listed and revoked; device and login activity is recorded | MVP | P03 | P001 §12 |
| SEC-006 | Sensitive actions create audit records that the application cannot alter | MVP | P03 | P001 §12 |
| SEC-007 | Authentication, checkout and public endpoints are rate limited | MVP | P03 | P001 §12 |
| SEC-008 | Uploaded files are validated, size-limited and served safely | MVP | P05 | P001 §12 |
| SEC-009 | Data is encrypted in transit, and at rest where appropriate | MVP | P01 | P001 §12 |
| SEC-010 | Secrets live outside the repository | MVP | P01 | P001 §12 |
| SEC-011 | Dependencies are scanned for known vulnerabilities | MVP | P01 | P001 §12 |
| SEC-012 | Sensitive operations support maker-checker approval | MVP | P09 | P001 §12 |
| SEC-013 | Admission identifiers are unpredictable and QR codes contain no unnecessary personal data | MVP | P08 | P001 §10 |
| SEC-014 | Online admission is atomic and prevents concurrent duplicates | MVP | P10 | P001 §10 |
| SEC-015 | Personal data can be exported, corrected, deleted or anonymized, within legal retention duties | MVP | P08, P13 | P001 §12 |
| SEC-016 | Backups exist and restoration has been tested | MVP | P13 | P001 §12 |
| SEC-017 | A person manages their own profile, password, address, devices and sessions | MVP | P03 | P004 §15, §16, §30 |
| SEC-018 | Organizers define their own roles, and nobody grants more than they hold | MVP | P03 | P004 §20, §23 |
| SEC-019 | Platform rights are separate from workspaces, given explicitly, and need two-step sign-in | MVP | P03 | P004 §26 |
| SEC-020 | People are told by email about important changes to their account | MVP | P03 | P004 §33 |
| SEC-021 | One-time codes work once, expire, are limited, and are never stored or logged readable | MVP | P05 | P006 §27, §52 |
| SEC-022 | An attendee session reaches only its own event, never a workspace or the console | MVP | P06 | P006 §31, §47 |
| SEC-023 | Deleting a temporary identity never deletes business records | MVP | P06 | P006 §38 |

## Non-functional

| ID | Requirement | Release | Phase | Source |
|---|---|---|---|---|
| NFR-RSP-001 | Every screen is usable from 320px to 1920px without unintended page-level horizontal scrolling | MVP | P02 | P001 §7 |
| NFR-ACC-001 | Interfaces target WCAG 2.2 AA | MVP | P02 | P001 §7 |
| NFR-THM-001 | Light and dark themes are both supported | MVP | P02 | P001 §8 |
| NFR-TOK-001 | Visual values come from central design tokens | MVP | P02 | P001 §8 |
| NFR-GLB-001 | No country, currency, phone format or timezone is hardcoded | MVP | P01 | P001 §11 |
| NFR-GLB-002 | Instants are stored in UTC, and events keep an IANA timezone | MVP | P01 | P001 §11 |
| NFR-GLB-003 | User-facing text is externalized for translation | MVP | P02 | P001 §11 |
| NFR-PWA-001 | The scanner can be installed as a Progressive Web App | MVP | P10 | P001 §4 |
| NFR-PRF-001 | Performance targets are set and met under load | MVP | P13 | Proposed; values in [QA_STRATEGY](../08-quality-assurance/QA_STRATEGY.md) |
| NFR-ENV-001 | Development, staging and production are separate | MVP | P01 | P001 §4 |
| NFR-DOC-001 | Documentation is updated with every change | MVP | P00 | P001 §1 |
