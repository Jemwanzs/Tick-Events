# Phase 06 plan: Event Book, Event Studio, event lifecycle and publishing

**Status:** Proposed 2026-12-21; not approved, not started. Requested by Development Prompt 007 (P007, [full text](../10-project-governance/prompts/P007.md)). It starts when the Phase 05 report is approved, as P007 §2 and §71 require, and P05-M8 checks this plan against what Phases 04 and 05 really delivered. Every section of P007 is mapped in the [prompt register](../10-project-governance/PROMPT_REGISTER.md#p007-section-map). Decisions D-178 to D-187 and D-244 to D-255 are open with it, together with D-158, D-166, D-212, D-223 and D-239.

## Where the earlier phases stand (P007 §2)

Checked against the repository on 2026-12-21, not against the documents alone.

| Prompt | Phase | State |
|---|---|---|
| P001 to P003 | P00 to P02 | Approved. Manual checks of P02 still open: screen reader, real phones, real Safari (GAP-032) |
| P004 | P03 | In progress. Accounts, workspaces, roles, invitations, staff accounts and the account and workspace screens are merged (pull requests #20 to #37). Left: the second half of the workspace screens (P03-M11), then review and report (P03-M8) |
| P005 | P04 | Plan approved (D-032); not started |
| P006 | P05 | Plan proposed; not started. Attendee identities, codes and storage do not exist yet |
| P006A | Checkpoint | Done. React, Rust and PostgreSQL work together in CI and in a private `staging` copy on Railway (D-177). `production` holds the web app only, with no address (GAP-050) |

So the foundations P007 needs are partly real and partly planned. This plan names, for each part, what it needs from P03 to P05.

## Objective

Organizers create, prepare, publish and run events on their own, from a draft to a completed and archived event, and every change is checked by the backend, recorded and reversible only where the rules allow (P007 §3). One event record serves the Event Book, Event Studio, Event 360, the public page, attendee sign-in and the console.

## Scope

**In:** event categories, references, the event record and its lifecycle; Event Studio; Event Book with dashboard, register and calendar; Event 360; venues and agenda; capacity, registration and commercial settings as configuration; event teams; approval before publishing; publishing, public page, preview and registration QR; documents; rescheduling, postponement, cancellation, completion, reopening, archiving and duplication; attendee event access, attendee sessions, completion cleanup (D-158); entitlements; console view; notices to the team; tests and documents.

**Out** (P007 §68): the full Design Studio and banner generator (P07); the registration form builder, ticket categories, stock, holds, orders, tickets and admission QR codes (P08); payments, refunds and settlements (P09); gates and scanning (P10); invitation lists, approval-based registration, attendee messages and session-level operations (P11); discovery listings and search (P07, D-244).

| Item | Belongs to | Why |
|---|---|---|
| Recurring series | P15 (FR-EVT-007), D-248 | Duplication covers repeated events now. The series model is written down so that P08 tickets can name an occurrence later |
| Session capacity and session entitlements | P08 and P11, D-249 | They limit registration and admission, which do not exist yet. The agenda itself is in P06 |
| Paid, mixed and donation events going public | P09, D-254 | Payment readiness cannot be met before payments exist. They can be prepared as drafts |
| Private events by invitation list | P11 (FR-EVT-005), D-247 | P06 protects private events with an unguessable access link |
| Attendee sign-in on a hosted copy | An SMS provider (D-238, DEP-015) | Codes reach only a developer's folder until then |

## What it needs first

| Needed | From | Without it |
|---|---|---|
| Workspaces, roles with end dates, invitations, audit, the job queue, email | P03 | Nothing here can start |
| Markets and currencies, plan versions and entitlements, platform approvals, legal document versions, console shell | P04 (M2, M4, M5, M6) | No currency list, no limits to enforce, no shared approval records, no console page |
| Workspace preferences, branding, activation state, object storage, attendee identities and the code engine | P05 (M2 to M7) | No defaults for new events, no images or documents, no way to tell whether a workspace may publish, no attendee sign-in |
| A public address for the web app (DEP-009) and hosting of the API (D-153, GAP-050) | Owner | Public pages and the QR code work in tests only |
| An SMS provider (D-238) | Owner | Attendee sign-in works on a developer's computer only |
| Legal guidance on what attendees must be told on postponement or cancellation (GAP-052) | Counsel | Reasons are recorded; attendee messages wait for P08 and P11 anyway |

## Design rules

1. **One event record.** Every Event Book view, filter, count, calendar, the public page and the console read the same `events` rows. No table per tab or per state (P007 §4, §53).
2. **States change only through the lifecycle service.** No endpoint takes a status value. Each action has its own route, checks state, permission, workspace state, approval and entitlements in one transaction, records history and is safe to repeat (P007 §36).
3. **Store decisions, calculate time.** People's decisions are stored. Labels that follow from the clock or from stock, such as Live, Upcoming or Registration open, are calculated, so they can never contradict each other (D-179, refining D-212).
4. **The workspace is never taken from the browser.** The event's workspace is the one in the address, checked against the person's membership, as for every workspace route since P03-M5 (P007 §11).
5. **Public means published, and only what is public.** The public API returns a separate, smaller shape: never the team, history, private documents, meeting links, internal notes or anything about attendees (P007 §26, §28).
6. **Configuration now, behaviour with its phase.** Capacity, registration and commercial settings are stored and validated in P06, and enforced by the phase that sells or admits. Nothing is shown as working before it does (P007 §17, §21, §22).
7. **Completion is the only trigger for attendee cleanup,** and it touches only that event, as the [contract](../05-functional-modules/ATTENDEE_IDENTITY.md#completion-contract-with-p06-p006-35-42-45) says (P007 §42, §43).
8. **No extra infrastructure.** Timed actions use the PostgreSQL job queue (D-112); images and documents use the storage approved for P05 (D-237); QR codes use `uqr`, already approved; no map, calendar or editor service.

## The event record

### Reference (D-178, P007 §7)

Each event has a UUID v7 as its identifier, used in every API path and never shown as proof of anything, and a reference such as `TE-EVT-2026-000123` for people. The number comes from one PostgreSQL sequence, so two requests at the same moment can never get the same one, and a deleted draft's number is never given again; gaps are allowed. The year is the year of creation in UTC. A reference never changes, even when the event is renamed or moved to another year.

### Categories (D-245, P007 §8)

The platform keeps the categories, starting with the twenty of P007 §8, in console configuration (an addition to P04-M4). Each has a stable key, names per language and an active flag. A workspace may add its own subcategories under a category. A disabled category is offered to no new event and stays on the events that have it. Category, format, visibility and commercial model are four separate fields.

### Times (D-184, P007 §12)

The organizer's local date and time and the event's IANA zone are stored with the instant they mean, for the start, end, doors opening and registration window. The backend recalculates every instant in PostgreSQL and refuses times that the clocks skip or repeat, as the forms already do (D-123). End must follow start; registration must close no later than the end, unless the organizer allows registration at the door. Tests use `Europe/London` and `America/New_York`.

### Format, venue and virtual access (D-250, D-185, P007 §9, §15, §16)

- Physical and hybrid events need a venue; virtual ones do not.
- Venues belong to the workspace and can be reused, or created from the Studio. They hold name, country, region, town, address, description, capacity, contact, parking, accessibility and entry notes, and optional coordinates typed in, with no map service (P007 §15). Rooms are named parts of a venue. Gates come with P10.
- Virtual details have two parts: public instructions, shown on the page, and the private meeting link and codes, encrypted with `ring` (D-157), shown only to the event's team and later delivered to attendees by P08. No meeting service is connected.

### Agenda (D-249, P007 §13)

Days follow from the event's dates. Sessions have a title, description, local start and end in the event's zone, room, speaker names, track label and visibility. Each must lie inside the event's times; parallel sessions are allowed. Session capacity is stored and not enforced until P08.

### Capacity, registration and commerce (P007 §17, §18, §21 to §23, D-254, D-255)

| Setting | Stored in P06 | Enforced by |
|---|---|---|
| Limited or unlimited; physical, virtual and reserved capacity | Yes, checked against the venue and the plan's limit | P08, in the database, counting confirmed bookings and live holds |
| Most per order and per verified number | Yes | P08 |
| Waitlist, group registration, registration terms | Yes | P08 and P11 |
| Registration required or not, window | Yes | P08 |
| Free, paid, mixed, donation | Yes. Only free events can be published before P09 | P09 |
| Currency | Default from the workspace's market; others from that market's list (P04-M4). Locked once an order exists (P08) | P08, P09 |

A mobile number is never a unique key for a booking or ticket (P006, P007 §17).

### Description and contacts (D-183, P007 §11)

Descriptions use a small set of formatting: paragraphs, headings, lists, bold, italic and links. They are stored as text in that format, checked by the backend, and turned into page elements by our own code, never inserted as HTML, so scripts and embedded content cannot appear (P007 §11, §60). Public contact email and number are the organizer's own and are optional.

## States and transitions (D-179, D-180, P007 §35 to §47)

| Dimension | Values | Stored or calculated |
|---|---|---|
| Stage | Draft, Scheduled, Postponed, Cancelled, Completed, Archived | Stored |
| Restriction by the platform | None, Restricted (P007 "Suspended") with reason | Stored, apart from the stage so that lifting it returns the event as it was |
| Approval | Not required, Not submitted, Pending, Approved, Returned, Rejected | Stored, for the version submitted |
| Publication | Unpublished, Publication scheduled, Published, Withdrawn | Stored |
| Live, Upcoming, Ended, Awaiting completion | – | Calculated from the stage and the clock (D-180) |
| Registration | Not yet open, Open, Paused, Full, Closed | Calculated from the window, the stage and a stored pause; Full from P08 |
| Commercial readiness | Not applicable, Needs configuration, Needs verification, Ready, Restricted | Calculated from the workspace's activation (P05) and the settings |

| Action | From | To | Needs |
|---|---|---|---|
| Create, duplicate | – | Draft | `events.create`; entitlements |
| Submit, withdraw | Draft | Draft (approval Pending, Not submitted) | `events.submit`; complete configuration |
| Approve, return, reject | Draft, approval Pending | Draft (Approved, Returned, Rejected) | `events.approve`, not the submitter (D-246) |
| Publish now or at a time | Draft or Scheduled | Scheduled, Published or Publication scheduled | `events.publish`; the checks of P007 §31, again when a scheduled time comes |
| Withdraw from public | Scheduled, Postponed | Publication Withdrawn | `events.publish`; reason |
| Reschedule | Scheduled, Postponed | Scheduled, with new times | `events.reschedule`; reason; previous times kept |
| Postpone, resume | Scheduled; Postponed | Postponed; Scheduled | `events.postpone`; reason; registration as chosen |
| Cancel | Draft, Scheduled, Postponed | Cancelled | `events.cancel`; reason; access kept for refunds and support (D-239) |
| Complete | Scheduled, once it has started | Completed | `events.complete`; impact summary; confirmed identity (D-253) |
| Reopen | Completed | Scheduled, registration closed | `events.reopen`; reason; the limits of D-252 |
| Archive, unarchive | Completed, Cancelled; Archived | Archived; previous stage | `events.archive` |
| Delete | Draft never published, with no access or documents | Gone; reference not reused | `events.drafts.delete` (D-251) |
| Restrict, lift | Any | Same stage, Restricted or not | Platform permission and reason (console) |

Nothing becomes Completed because its end time passed; it shows as Awaiting completion until someone with the permission confirms (P007 §41). Every action writes `event_history` with the previous and new values, reason, person, time and approval reference, and an audit record. A request carries a request key, so a repeated click does nothing new.

### Completion (P007 §41 to §45)

Before confirming, the organizer sees: name and times, stage, registration state, team members with event roles, attendee access counts, cleanup exceptions from other events of this workspace, and, from P08 and P09, open orders and refunds. Then one transaction records the time, closes registration and adds the `event.completed` job, exactly as the [contract](../05-functional-modules/ATTENDEE_IDENTITY.md#completion-contract-with-p06-p006-35-42-45) says. The completion summary in Event 360 shows the job's counts and state, and keeps three things apart: the event is completed, the cleanup is done, and money matters are closed (P09).

## Event Studio (P007 §10)

The ten steps of P007 §10, on one record, each saved on its own with its real state (saving, saved, failed):

| Step | In P06 |
|---|---|
| 1 Basics | Yes |
| 2 Date, time and agenda | Yes |
| 3 Format and venue | Yes |
| 4 Capacity | Yes |
| 5 Registration | Settings only; the form builder is P08 |
| 6 Tickets and commerce | Model and currency; ticket categories are P08 |
| 7 Branding | Logo, cover, colours, sharing image, with the storage of P05 |
| 8 Team | Yes |
| 9 Visibility and publishing | Yes |
| 10 Review | The backend's checklist; publish or submit |

Steps can be visited in any order and skipped when optional. Quick creation (FR-EVT-001) is the same Studio showing only the required steps. Steps that belong to later phases are hidden until then (roadmap adjustment 3). Two people editing the same event see a version conflict rather than overwriting each other.

## Event Book and Event 360 (P007 §4 to §6, §34, §49)

- **Dashboard:** counts by stage, publication and registration state, from one query. Figures for registrations, tickets, attendance and money say "Not available yet" until their phases (P005 rule).
- **Register:** the columns of P007 §6 that exist, server-side search, filters, sort and pages, chosen columns remembered on the device, cards below 768px, export of the visible columns with `events.export`.
- **Views:** the groups of P007 §4 are saved filters over the register, not separate pages with their own data.
- **Calendar:** month, week, day and agenda views built from our components and `@internationalized/date`, already installed (D-186). Times in the workspace's reporting zone, with the event's zone shown where it differs. No dragging to reschedule.
- **Event 360:** Overview, Details, Agenda, Venue, Registration, Tickets, Attendees, Branding and sharing, Team, Money, Documents and History: P007 §34 less Operations, which has nothing to show until gates and event-day work exist (P10, P11). A tab whose content belongs to a later phase shows what exists and names what comes later, without dead buttons.

## Teams and permissions (D-181, P007 §33, §55)

Workspace roles apply to every event, as now. An event role grant gives one of the workspace's roles for one event only, optionally until a time, so a scanner agent or an auditor can be placed on a single event. A person's rights on an event are their workspace rights plus the grants for that event. The giving rules of D-168 apply unchanged: nobody gives what they do not hold. Attendee identities can never hold either.

Permissions, adapted to our naming (dots, no underscores) and active only when their action is built:

| Permission | P007 name |
|---|---|
| `events.read` | `events.read`, `events.dashboard.read` |
| `events.create` | `events.create`, `events.duplicate` |
| `events.details.update`, `events.schedule.update`, `events.registration.update`, `events.commercial.update`, `events.branding.update` | `events.edit`, `events.schedule.manage`, `events.registration.configure`, `events.ticketing.configure`, `events.branding.manage` |
| `events.venues.manage`, `events.documents.manage`, `events.team.manage` | `events.venues.manage`, `events.team.manage` |
| `events.submit`, `events.approve`, `events.publish` | The same, with `events.unpublish` |
| `events.reschedule`, `events.postpone`, `events.cancel`, `events.complete`, `events.reopen`, `events.archive`, `events.drafts.delete` | The same, with `events.delete_draft` |
| `events.export`, `events.history.read`, `events.cleanup.read`, `events.cleanup.retry` | `events.export`, `events.audit.read`, the same |
| – | `events.start`: not needed, because Live is calculated (D-180) |

The default roles get these in P06-M2, recorded in [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) and approved with that milestone.

## Approval (D-246, P007 §32)

A workspace setting says whether events need approval before publishing; it is off by default. Anyone holding `events.approve` for that event may decide, except the person who submitted. A decision applies to the version submitted. A change to dates, venue, visibility, commercial model or a reduction of capacity after approval returns the event to Not submitted. Requests and decisions use the approval records of P04-M2, with the workspace's id, so there is one approval mechanism. Departments do not exist, so departmental approval is not offered. SyncScore's own review of risky events is a console restriction, not part of this (D-223).

## Publishing and the public page (D-244, D-247, D-182, P007 §26 to §31)

- **Address:** `/e/{slug}`, unique across the platform, made from the name, normalized, with a number added on collision and reserved words refused. Changing it keeps the old one as a permanent redirect, and an old address is never given to another event (D-182).
- **Visibility:** Public (listed later in P07's discovery), Unlisted (anyone with the address), Private (the page and API answer only with an access link holding a random token, which the team can replace). An unlisted address is not treated as a secret. Private and unpublished events give the same "not found" as a missing one.
- **Page:** banner, name, category, description, organizer, times in the event's zone, venue or virtual format, agenda, registration state, public contacts and terms, sharing links. Search engines are told not to index unlisted and private pages. Until P08 the page states that registration is not available yet rather than showing a button (P007 §28, P002).
- **Registration QR:** contains only the page address, made with `uqr`, downloadable as SVG and PNG, captioned so it cannot be taken for a ticket, and proven by decoding it in tests, as the two-step sign-in QR is today. It does not change when the name or details change, because the address does not (P007 §29, D-008).
- **Preview:** inside the workspace for the event's team, at phone, tablet and desktop widths and in both themes, clearly marked. No preview link leaves the workspace in P06 (P007 §30).
- **Publishing** checks, in the backend: workspace state and activation, verification and market for the activity, entitlements, complete configuration, valid times, venue for the format, registration settings, visibility, accepted terms, approval, and for anything not free, payment readiness. A scheduled publication runs as a job of the PostgreSQL queue and checks all of these again when it runs (D-187, P007 §31).

## Documents (P007 §51)

Programme, venue agreement, permit, terms, instructions, other. Uploaded to the storage of P05 with the same checks of type, size and content; private by default and reached through short-lived links after a permission check; a document marked public appears on the page. Replacing keeps the previous version until deleted.

## Duplication (P007 §48)

Copies the details, category, venue, agenda pattern, settings, branding and optionally the team. Never copies attendee access, sessions, codes, approvals, history or completion. The copy is a Draft with a new id, reference and address, and needs new dates before it can be published. Entitlements and approval apply again.

## Attendee identity (D-158, P007 §19, §42 to §45, §64)

Built here because it names an event. P007 agrees with P006 and adds nothing to the [contract](../05-functional-modules/ATTENDEE_IDENTITY.md): `event_attendee_access` and `attendee_sessions` reference `events` by a real foreign key; a session for one event is refused at another; completion revokes and cleans up that event only; identities still needed elsewhere are kept; postponement and cancellation follow D-239; the cleanup job survives restarts and can be retried. Every scenario of P007 §64 and P006 §55 and §56 runs against PostgreSQL with real events.

## Platform console (P007 §53)

A console page over the same `events` rows: totals by organizer, country, category, stage and publication, restricted events, and cleanup jobs that failed or held identities. Staff may restrict or lift an event with a reason, under the P04 approval rules. They see event details, never attendee identities, numbers or sessions.

## Entitlements (P007 §54)

Each action asks the entitlement service of P04-M5: active events, published events, capacity, event team size, formats, branding, private events. The screens show the limit and the reason the backend gives; no plan names or limits are written into the frontend. Lowering a limit stops new actions and never removes existing attendee access.

## Notices (P007 §50)

Email to the people concerned, through the existing outbox: submitted, approved, returned, rejected, published, publication failed, team assignment, rescheduled, postponed, cancelled, completed, cleanup exceptions. One notice per action even when the request is repeated. Delivery outcomes are recorded as for other email. Attendee messages come with P08 and P11.

## Data

P007 §56 lists possible tables and asks to adapt them.

| P007 | Here | Isolation |
|---|---|---|
| `events`, `event_configurations`, `event_registration_configurations`, `event_capacity_configurations`, `event_commercial_configurations`, `event_branding`, `event_schedules` | `events`: one row per event; these settings are one-to-one with it, so they are columns, typed and checked | `tenant_id`, forced policies |
| `event_categories`, `event_subcategories` | `event_categories` (platform, with names per language), `event_subcategories` (workspace) | Platform; `tenant_id` |
| `event_days`, `event_sessions`, `event_tracks` | `event_sessions`; days follow from dates, tracks are a label | `tenant_id` |
| `venues`, `venue_rooms`, `event_venues` | `venues`, `venue_rooms`; the event holds its venue | `tenant_id` |
| `event_team_assignments` | `event_role_grants` | `tenant_id` |
| `event_publication_records`, `event_lifecycle_history`, `event_schedule_history`, `event_completion_records` | `event_history`, one row per action with the changed values; the cleanup job's own record holds completion counts | `tenant_id` |
| `event_slug_history` | `event_addresses`: every address an event has had | Platform-unique address, `tenant_id` |
| `event_documents` | `event_documents` | `tenant_id` |
| `event_series`, `event_occurrences` | None (D-248) | – |
| `approval_requests`, `audit_logs`, entitlements, plans | The tables of P03 and P04 | Unchanged |
| `event_attendee_access`, `attendee_sessions`, `attendee_cleanup_jobs` | As in ATTENDEE_IDENTITY; cleanup through the job queue | `tenant_id` and event |

No foreign key leads from orders, tickets or payments to attendee identities (D-166), and nothing cascades from an event into financial records (P007 §44).

## Milestones

P007 §61 in dependency order. Larger milestones may take more than one pull request.

| ID | Content | P007 | Done when |
|---|---|---|---|
| P06-M1 | Check of Phases 03 to 05 and hosting; threat model for events, public pages and uploads; ADR for the event record and lifecycle; documents reconciled | 06.1; §2, §66, §67 | Every earlier event rule agrees with P007 or is marked superseded |
| P06-M2 | Categories in the console; `events` with references; permissions and default roles; dashboard and register with filters; create and edit basics | 06.2; §4 to §8, §55 | Two simultaneous creations get different references; another workspace's events are never listed, counted or opened |
| P06-M3 | Studio steps 1 to 6 and 9; times and agenda; venues; capacity, registration and commercial settings; autosave and version conflicts | 06.3; §9 to §23 | Every case of P007 §62 that concerns configuration passes, including daylight saving |
| P06-M4 | Event 360; event role grants; documents; history | 06.4; §33, §34, §51, §52 | A person granted one event cannot reach another, by screen or API |
| P06-M5 | Approval; publishing now and scheduled; addresses; preview; public page; registration QR; branding images | 06.5; §24 to §32 | A private or unpublished event is absent from every public answer; the QR decodes to the address |
| P06-M6 | Reschedule, postpone, resume, cancel, complete, reopen, archive, delete drafts, duplicate | 06.6; §36 to §48 | Every transition not in the table is refused by the backend; repeating any action changes nothing |
| P06-M7 | Attendee event access and sessions; completion trigger; cleanup; summary | 06.7; §19, §42 to §45, §64 | Every scenario of P007 §64 and P006 §56 passes against PostgreSQL |
| P06-M8 | Console page and restrictions; entitlements; calendar; notices; security, concurrency and regression tests; screenshots; report; Phase 07 plan | 06.8; §49, §50, §53, §54, §62 to §65, §70 | Findings closed or recorded; work stops for approval |

Each milestone brings its own screens, tested at 320, 768 and 1280px, in both themes and by keyboard.

## Acceptance criteria

- **P06-A1** An organizer creates an event, leaves it and resumes it on another device with nothing lost; two people editing at once never overwrite each other silently.
- **P06-A2** References are unique under concurrency, never reused, and never accepted as proof of access.
- **P06-A3** Every state change goes through its own action, is refused when not allowed, is recorded with reason and person, and is safe to repeat.
- **P06-A4** Times are stored with their zone; skipped and repeated local times are refused by the backend; daylight-saving tests pass.
- **P06-A5** Physical, virtual and hybrid events ask only for what their format needs; private meeting details never reach a public answer.
- **P06-A6** An event role grant opens that event only; nobody gives rights they do not hold.
- **P06-A7** With approval switched on, nothing is published without a decision by someone other than the submitter.
- **P06-A8** Publishing, now or scheduled, checks every prerequisite in the backend at the moment it happens; paid events cannot be published before P09.
- **P06-A9** Private, unpublished and other workspaces' events give the same "not found" in every public and workspace answer; old addresses redirect and are never reused.
- **P06-A10** The registration QR decodes to the event's address, and is labelled so that it cannot be mistaken for a ticket.
- **P06-A11** Completing an event revokes and cleans up that event's attendee access only; every scenario of P007 §64 passes against PostgreSQL.
- **P06-A12** Figures that need later phases say so, and no dead control appears.
- **P06-A13** Every check of Phases 01 to 05 still passes, and first-load JavaScript for visitors stays within 150 KB, including the public event page.
- **P06-A14** The report covers P007 §70, parts A to O, and says plainly what waits for hosting, an address, storage, the SMS provider and counsel.

## Risks

| Risk | Response |
|---|---|
| The phase is the largest so far and depends on all of P04 and P05 (R-025) | Eight milestones; P05-M8 reviews this plan first; configuration before behaviour |
| A private or unpublished event leaks through a public answer, a count or a preview (R-026) | One public shape built from published rows only; tests that compare a private event with a missing one |
| Event-level grants widen access by mistake (R-027) | One function decides rights for an event; tests for every route with a grant on another event |
| Cleanup removes an identity another event still needs (R-023) | The contract's locking; the tests of P007 §64 |
| Hosting, address, storage or SMS approval comes late | The milestones that need them are last in their group, and the report names what is blocked |
