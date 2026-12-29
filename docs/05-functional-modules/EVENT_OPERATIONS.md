# Event operations

**Status:** Outline from Development Prompt 012, recorded 2026-12-29. Nothing is built. Mechanisms are Proposed until the Phase 11 plan is approved. Phase 11.

Covers M09 Event Operations and M14 Partners & Sponsors in the [organizer workspace](ORGANIZER_WORKSPACE.md), and the personal workspace for event staff. The prompt is [P012](../10-project-governance/prompts/P012.md); its [section map](../10-project-governance/PROMPT_REGISTER.md#p012-section-map) says where each section is handled.

## Shape asked in P012

Organizers plan, staff, run and close each event from one set of records: departments and teams, a workforce with event-limited assignments, shifts and staff attendance, tasks and checklists, a readiness score, the programme and run of show, speakers, partners, sponsors, vendors, exhibitors and booths, resources and logistics, budgets and expense requests, walk-in registration with cashier sessions, incidents, announcements, a command centre, feedback, closure and a post-event report. Small events switch on only what they need (§5); the plan's entitlements decide what is offered (§107).

| P012 item | Decision |
|---|---|
| Scope, milestones and MVP boundary | D-307 |
| Workforce identity, temporary access, conflicts across organizers | D-308 |
| Classification and compensation | D-309 |
| Walk-in registration | D-310 |
| Cash, cashier sessions and reconciliation | D-311 |
| Readiness score and opening approval | D-312 |
| Closure and completion | D-313 |
| Drafts on the device | D-314 |
| Feedback after attendee cleanup | D-315 |
| Attachments and documents | D-316 |
| Announcements and channels | D-317 |
| Partners, sponsors, vendors and exhibitors | D-318 |
| Budgets and expense requests | D-319 |
| Permissions and role templates | D-320 |

## One record, many views

Operations add no second copy of anything another module owns. Each view reads the home module's records.

| Need | Home | Rule |
|---|---|---|
| Event, dates, zone, state, completion | Event Book (P06) | Operations never change the event's state; completion is the one lifecycle action (D-313) |
| Programme sessions | The P06 agenda (D-249) | Operations add run-of-show cues, actual times and statuses beside it; cues never reach public pages |
| Walk-in tickets and orders | Ticket Book and orders (P08) | A channel on the order (D-310); stock changes only in one transaction that cannot go below zero |
| Payments at the desk | Payments (P09) | Verified by the provider, or recorded cash under D-311 |
| Staff passes, session and immediate admission | Access control (P10) | One credential service and one admission engine; workforce attendance never uses a ticket entitlement |
| People and sign-in | Accounts (P03), assignments | D-308: no second sign-in system |
| Plan limits | Entitlement service (P04-M5, D-305) | A lapsed plan never stops admission, incident reporting or access to money owed (D-226) |
| Approvals | [ADR 0008](../adr/0008-approvals-by-a-second-person.md) | No self-approval |
| Files | Object storage (DEP-014) | D-316 |
| Messages | Email worker (P03) | D-317 |
| Ledger, payables, compensation | Finance (P12) | Operations keep records only (D-309, D-319) |

## Rules that hold throughout

- Every table has `tenant_id` with forced row policies, and every endpoint ships with a cross-tenant test. Rights come from the assignment's role on that event, checked in the backend.
- Money is integer minor units with an ISO 4217 code. Estimated, committed, approved, recognized and paid amounts stay separate stages.
- History is kept: task, incident, programme and resource changes add records, and corrections add compensating records rather than deleting.
- Overdue, late and absent are derived from times and states, never set by hand, and absent only after the shift and its grace period end.
- Times are UTC instants shown in the event's IANA zone; shifts may cross midnight.
- Figures in the command centre come from records and have a written definition; a figure that is not configured says so.
- Incident tools coordinate. For medical, security or life-safety cases the screen points first to venue responders and local emergency services, and medical and security details are limited to named roles.
- Readiness is never described as a safety certificate.
- No biometrics, no tracking between check-ins, and no claim of labour-law, data-protection or large-event readiness without evidence.

## Out of scope in Phase 11

Payroll and HRMIS, procurement, enterprise asset and fleet management, the general ledger, payables and receivables, tax filing, workforce payouts, certified emergency or crowd-safety systems, facial recognition, offline money or admission, and the subscription billing lifecycle (P012 §129). Integration contracts may be written for them.

## Missing before the Phase 11 plan

- Decisions D-307 to D-320.
- Object storage (DEP-014) and a malware scanning service (GAP-062).
- An SMS provider for anything beyond email (DEP-011, DEP-015).
- Printers and phones for passes and receipts (GAP-059).
- The P06, P08, P09 and P10 plans approved, since Phase 11 builds on each.
