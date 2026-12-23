# Phase 08 plan: registration, attendees, ticket categories, inventory, orders and digital tickets

**Status:** Proposed 2026-12-24; not approved, not started. Requested by Development Prompt 009 (P009, [full text](../10-project-governance/prompts/P009.md)). It starts when the Phase 07 report is approved (P009 §2, §97), and P07-M9 checks this plan against what Phases 04 to 07 really delivered. Every section of P009 is mapped in the [prompt register](../10-project-governance/PROMPT_REGISTER.md#p009-section-map). Decisions D-270 to D-286 are open with it, together with D-114, D-210, D-218, D-221, D-238 and D-240.

## Where the earlier phases stand (P009 §2)

| Prompt | Phase | State on 2026-12-24 |
|---|---|---|
| P001 to P003 | P00 to P02 | Approved; manual device checks still open (GAP-032) |
| P004 | P03 | Built and merged; report awaiting approval (#43) |
| P005 to P008 | P04 to P07 | Plans written; nothing built. No console, onboarding, attendee identity, events, public page or Design Studio yet |

Everything P009 §2 asks to verify (attendee identity, events, publication, the registration QR, the Design Studio, entitlements, approvals) comes from Phases 04 to 07. This plan names what each milestone needs and cannot start before them.

## Objective

People find a published event, verify their mobile number for that event, register through a form the organizer designed, choose tickets, and receive a secure digital ticket and pass, without overselling and without a permanent account. Organizers manage forms, categories, inventory, orders, attendees and tickets from the Attendee Book, Ticket Book and Orders, on one event record (P009 §3).

## Scope

**In:**
- Registration settings, the form builder and field library, default form, conditional rules, form versions, form templates (P009 §5, §10 to §15).
- The public registration flow on the event page from P06, through every entry channel, with event-scoped mobile verification (§7, §16 to §18).
- Registration states and approvals, including approval-based and invitation-only registration (§19, §20; D-271).
- Ticket categories, sales windows and visibility; inventory pools; atomic holds and their expiry; waitlists (§21 to §30).
- Group bookings and named or bearer holders (§31, §32).
- Attendee Book with dashboard, register and Attendee 360; organizer-assisted and bulk registration (§33 to §37).
- Orders, references, lifecycle and Order 360; prices, currencies, fee and tax configuration; promotion codes; complimentary tickets (§38 to §45).
- The single issuance service; free tickets; paid orders kept pending until P09 (§46 to §48).
- Ticket identity, the private admission credential, the hidden manual code, ticket states (§49 to §53).
- Ticket designs and the CR80 pass through the Design Studio; delivery; the attendee event portal (§54 to §58).
- Resend, reissue, transfer, amendments, cancellations, effects of event cancellation and rescheduling (§59 to §63).
- Ticket Book with dashboard, register and Ticket 360; entitlement records for P10 (§64 to §68).
- Notifications through the P03 email engine, settings, console areas, commercial limits, permissions, audit, reports and exports (§69 to §74, §80).
- The contracts for payments (P09) and admission (P10) (§78, §79).

**Out** (P009 §94): live payments of every kind, settlement, reconciliation, refund execution, chargebacks, the scanner, admission consumption, offline scanning, gates, attendance monitoring, reserved seating, resale, video conferencing, mobile wallets. Paid events still cannot be published before P09 (D-254); P08 builds and tests their orders up to "pending payment".

| Brought forward by P009 | Was in | Decision |
|---|---|---|
| Approval-based and invitation-only registration (FR-EVT-005) | P11 | D-271 |
| Promotion codes (part of FR-PRM-001) | P11 | D-271; campaigns and referrals stay in P11 |
| Ticket transfer (FR-TKT-006) | P15 | D-271 |
| Waitlists, group booking, bulk import, complimentary tickets | Not planned | D-271 |

## What it needs first

| Needed | From | Without it |
|---|---|---|
| Attendee identity, code engine, text-message transport | P05 (D-159, revised by D-270) | No verification |
| An SMS provider in production | D-238, DEP-015 | Verification works only in development, where codes go to a local file. Production registration stays closed, and the report says so (P009 §7) |
| Event record, lifecycle, completion and cleanup, public page, registration settings, event roles | P06 | Nothing to register for |
| Design Studio document and renderer | P07 (D-256, D-266) | No ticket or pass artwork |
| Approvals engine, entitlements, markets and currencies, console, support access | P04 | No approvals, limits or console areas |
| Object storage | D-237 | No stored ticket files; they are drawn on request instead |
| Email transport and worker | P03 (exists); hosting GAP-050 | No email delivery outside development |
| Legal review of retention and attendee data | C-07, C-11, GAP-046 | Retention rules built with proposed periods, not switched on for real data |

## Design rules

1. **Separate records for separate facts.** Registration, order, payment, ticket, credential, attendee and admission each have their own record and states. No single status field describes them all (P009 §19, §40, §53; FR-TKT-005).
2. **The database keeps the count.** Availability is changed only by one transaction that cannot go below zero; the application's checks are extra, never the guard (§25 to §27, §76).
3. **One issuance service.** Only it creates tickets and credentials, once per eligible order line quantity, keyed so that a retry issues nothing new (§46).
4. **No active ticket without eligibility.** Verification, approval, committed stock, required details and payment (verified, not required or authorized as complimentary) all come first (§18, §46).
5. **A mobile number is for sign-in only.** It is scoped to one event, never a credential, never unique across events or tickets, and opens nothing else (§6, §8; P006).
6. **Credentials stay private.** Random, at least 128 bits, stored as a keyed lookup hash and encrypted; never in a design, a promotional export, a log, an audit record, a notification body or an export file (§50, §57, §74, §80).
7. **Money is exact.** Integer minor units with an ISO 4217 code and the currency's own number of decimals; pricing frozen in a snapshot at confirmation (§42).
8. **Nothing pretends.** No payment simulation in production, no check-in figures before P10, no wallet buttons, and no control that looks working when its dependency is missing (§48, §33, §57, §94).

## Attendee identity (D-270, P009 §6 to §9)

P009 §6 recommends tenant, event and number as the identity's scope. D-159 proposed one platform row per number with access rows per event. This plan recommends adopting P009's scope, before P05 builds it:

| | D-159 (proposed) | P009 §6 (recommended) |
|---|---|---|
| Row | One per number on the platform | One per tenant, event and number |
| Unique on | The number's lookup hash | Event and lookup hash |
| Cleanup on completion | Check every other event's access before deleting | Delete that event's rows; nothing else is touched |
| Linking a person across organizers | Possible inside the database | Not possible without the number itself |

The keyed hash, encryption, sessions, cookie and extractor of D-159 stay. P009 §6 distinguishes five roles, which become separate fields: the identity that signed in, the booking contact, the purchaser on the order, the ticket holder and the beneficiary. Each business record keeps its own minimal copy (D-166), so deleting an identity never breaks an order, ticket or audit record.

On completion (P009 §9, reusing the P06 job): sessions and open codes end; the event's identities go; orders, tickets, financial and audit records stay, with personal details reduced as the retention matrix says. Receipts and support after an event use the order's own link and a fresh code, as D-240 proposes, never a kept account.

## Registration (P009 §5, §10 to §20)

- **Settings:** the twenty options of §5 as event configuration (extending P06's registration settings), checked by the backend on every request. Workspace defaults come from the settings of §70.
- **Form builder:** a form is a versioned document of sections and fields from a registry of field types. The frontend draws whatever the registry and the form describe; no field is written into a component (§10, FR-REG-001).
- **Field library:** the types of §11. Sensitive fields (date of birth, gender, professional numbers) are never required by default and say why they are asked. File fields wait for storage and the upload rules of P05, and accept documents only, never identity scans by default.
- **Default form:** mobile number and full name required; email, nationality and organization optional; terms where the event has them; the privacy notice always linked (§12). Platform fields cannot be removed.
- **Conditional rules:** declarative show, hide, require, make optional, show section and limit options, evaluated by the same rules in the browser and the backend. Rules are checked for cycles when saved. No organizer code runs anywhere (§13).
- **Versions:** publishing creates an immutable version. Each submission names its version. A new required field leaves confirmed attendees valid and lists them for a request to complete it (§14).
- **Templates:** the twelve of §15 as console data; organizer templates lose every event-specific value (§15).
- **Public flow:** the steps of §18 on the P06 event page, from 320px, with the server's countdown during a hold. The page shows ticket categories and prices from P08 and the artwork published by the Design Studio; it keeps no branding of its own (§16).
- **Entry channels:** URL, registration QR, organizer site, social link, invitation link, organizer-assisted and walk-in all use the same engine; the source is recorded without personal data. An embeddable widget waits for a security review of framing and is not built in P08 (§17; GAP-058).
- **States:** those of §19 with checked transitions, apart from the order's and the ticket's.
- **Approvals:** automatic, or manual through the P04 engine by event or category, never by the submitter. A registration awaiting approval holds no stock; approval opens a hold for the configured period (§20; D-271).
- **Invitation-only:** invitations carry a random token, are bound to the invited number when used, can expire and be revoked, and are counted against their allocation.

## Ticket categories and inventory (P009 §21 to §30)

- **Categories:** the fields of §22, free and paid in one event, the currency of the event (D-255). The examples of §21 are template data, never types in code (FR-TKT-001, FR-TKT-002).
- **Sales windows:** start and end in the event's zone, checked by the backend; a price change creates a new category version, and orders keep their snapshot (§23).
- **Visibility:** public, hidden, invitation only, organizer allocation only, access code, disabled, archived. Hidden categories are absent from every public answer, and asking for one by id answers like a missing one (§24). The public sees an availability label computed by the backend ("Available", "Few left", "Sold out"), and exact counts only if the organizer chooses (D-275).
- **Pools:** each category draws from its own allocation, from a shared pool, or both, inside the event's capacity. Event days, sessions and zones are references prepared for P10 and P11, not a seating engine (§26).
- **Counters:** each pool row holds capacity, held, committed and blocked, with a check constraint that their sum never exceeds capacity. Every change is a row in an inventory movement log, so the counters can be rebuilt and audited (§25).
- **Holds:** one transaction locks the pools of a request in a fixed order (by id), checks and changes the counters, and creates the hold with its expiry. A request key makes retries return the same hold (§27). The default period is 10 minutes, within a platform maximum (D-272).
- **Expiry:** a job in the PostgreSQL queue releases expired holds, and every booking step checks expiry again, so a late job never lets an expired hold through (§28).
- **Late payment (for P09):** an expired hold never issues tickets. The payment service asks the ticketing service to reallocate in one transaction where stock and policy allow; otherwise the payment becomes a financial exception for refund. Never oversold (§29; D-272).
- **Waitlists:** entries by category with position and priority; when stock returns, the next eligible entry gets an offer that holds stock for the offer period, then the next. Joining guarantees nothing (§30; D-285).

## Orders (P009 §31, §32, §38 to §45)

- **Orders:** one event and one currency each; lines per category with the fields of §38; free, paid, mixed, group, complimentary and organizer-assisted.
- **References:** an internal id and a readable reference that reveals no sales volume and grants nothing by itself (§39; D-274).
- **States:** those of §40 for the order; payment states apart, set only by the payment service from P09 on. "Not required" for free orders.
- **Group bookings:** one booking contact for many holders, who need no number of their own; purchase limits count the whole order (§31).
- **Holders:** named during or after booking where policy allows; a category that requires names issues only when the name is there. Bearer tickets are marked as such. Changing a holder goes through transfer, never an edit (§32; D-282).
- **Pricing:** base price, discounts, fees and taxes as configured components with a responsibility (organizer, attendee or shared). Values come from P04 configuration, never from code. The attendee sees the total before confirming; the confirmed snapshot never changes (§42, §43; D-281).
- **Promotion codes:** fixed, percentage or complimentary; by event or category; total and per-contact limits, minimum quantity, dates, status. Redemption is held with the order's stock and released with it; a retry redeems once; no total below zero; a code never reveals a hidden category unless it is that category's access code (§44).
- **Complimentary tickets:** need `tickets.complimentary.issue`, a recipient, reason and source, use capacity, and are never recorded as payments (§45).
- **Order 360:** overview, lines, pricing, holders, tickets, history and notes, with actions that each check their own permission (§41).

## Tickets and credentials (P009 §46 to §53, §59 to §63, §67, §68)

- **Issuance:** the single service of design rule 3. Free orders are confirmed and issued in one flow after verification and any approval (§47). Paid orders wait in "pending payment"; development fixtures can mark a test order paid only in builds without the production flag, and no route for it exists in production (§48).
- **Identity:** the fields of §49, with a readable ticket number that is not a credential (D-274) and the design version used.
- **Admission credential:** random, at least 128 bits, scoped to event and ticket, with a version, revocation, rotation and expiry; stored as a keyed hash for lookup and encrypted for redrawing the QR (D-114). The QR carries a type prefix and the token only, no personal, payment or event details (§50, §51).
- **Manual code:** hidden by default, revealed by an authorized action, random from an unambiguous alphabet, unique in the event, and attached to the same credential record. Using either consumes the same entitlement in P10 (§52; D-273).
- **States:** pending issuance, issued, active, suspended, cancelled, revoked, expired, superseded, with checked transitions. Admission states are columns prepared for P10, never set in P08 (§53).
- **Entitlements:** explicit rows per ticket (event, day, session, zone, virtual access) with a usage policy; one admission per entitlement by default (§67). Private virtual access details stay encrypted and appear only in the attendee portal for that ticket (§68; D-185).
- **Resend and reissue:** resend delivers the same credential; reissue needs permission and a reason, revokes the old version and creates a new one, and uses no stock (§59).
- **Transfer:** where the category allows and before its deadline: the recipient verifies their number for the event, approval if configured, the holder changes, the old credential is revoked and a new one issued, and the order history stays (§60). No resale.
- **Amendments:** permitted fields by policy; a category change is a controlled amendment that rechecks stock, price, approval, payment and eligibility (§61).
- **Cancellations:** of a registration, order, ticket or part of a group. Free or unpaid: cancel, revoke, release stock by policy. Paid: record the decision, suspend or revoke, and create a refund obligation for P09; never marked refunded (§62).
- **Event cancellation and rescheduling:** registration and sales close, issuance stops, the configured ticket policy applies, attendees are told, refund obligations are recorded; rescheduling redraws ticket files from the event, without new orders or stock (§63; D-284).

## Ticket artwork, passes and delivery (P009 §54 to §58)

- **Ticket designs:** ticket and pass are design types of the Design Studio, using its document and renderer (D-256, D-266). The QR element in them is a placeholder; the authorized ticket job alone puts the credential in, at drawing time, and the result is stored privately or drawn on request. The design editor shows sample data, never a real credential (§54, §56; D-278).
- **CR80 pass:** 85.60 × 53.98 mm, landscape by default; QR on the left with an optional category mark; name, event, date and time, category and ticket number on the right; event and organizer branding and attribution. Mobile number and nationality are off by default, the number masked when switched on (§55; D-279, FR-PAS-002, FR-PAS-003).
- **Configuration:** the options of §56, within limits that keep the QR readable and the security elements present. Every exported pass and ticket is decoded in the job before delivery.
- **Delivery:** the attendee portal, PDF and PNG downloads, a secure ticket link that expires, an SMS link when a provider exists, email when given, and the device's share sheet. Messages carry links, never the credential. Wallet passes are not claimed (§57).
- **Attendee portal:** the event-scoped portal of P06 gains registration, booking, tickets, details, order summary, event information and help, with the actions of §58. No password, no organizer tools, nothing from other events.

## Organizer areas (P009 §4, §33 to §37, §64 to §66)

- **Attendee Book:** dashboard with real counts only, check-in figures marked as coming with P10; register with server-side search, filters, sorting, pagination, column choice, saved views and masking by permission; Attendee 360 with the tabs and actions of §35. Nothing from another event or workspace.
- **Organizer-assisted registration:** manual, by telephone, by invitation, walk-in, corporate group. A number typed by the organizer is not verified; the ticket is held until the attendee verifies, unless a verification exception is granted with permission, reason and audit (§36; D-277).
- **Bulk registration:** a template made from the event's form; CSV in P08, XLSX if its library is approved (D-276); validation, preview, valid and rejected rows, confirmation, processing by row in the worker with an import key, and a rejection report. Never creates paid orders or skips verification and eligibility (§37).
- **Ticket Book:** dashboard, register and Ticket 360 as §64 to §66 describe, with real figures only.
- **Orders:** register and Order 360.

## Settings, console, entitlements, permissions, audit (P009 §70 to §74)

- **Settings:** the registration, inventory, ticketing and privacy defaults of §70 under the workspace settings; platform security and retention always win.
- **Console:** the areas of §71 in the P04 console, showing totals. Seeing one workspace's attendee details requires purpose-bound support access with a case, reason, time limit and audit (D-280, FR-ADM-002).
- **Entitlements:** the limits of §72 as keys in the P04 entitlement service, enforced by the backend. A downgrade never cancels a booking or a ticket.
- **Permissions:** the names of §73, adapted to our dotted convention (for example `registration_forms.manage` becomes `registrations.forms.manage`, `attendees.sensitive_data.read` becomes `attendees.personal.read`). The full map is written in P08-M1 into [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md). Each applies by workspace and, through P06 grants, by event. Attendees hold none.
- **Audit:** the events of §74 with actor, tenant, event, action, entity, time, reason and changed fields, never codes, credentials or more personal data than needed, in the append-only audit of P03.

## Reports and exports (P009 §80)

Registration, attendee, ticket and order reports from real data, with event and date filters. Exports need their own permission, are made in the worker, are audited, expire, and contain no credential. Every cell that starts with `=`, `+`, `-`, `@`, a tab or a carriage return is escaped against formula injection (FR-RPT-002).

## Notifications (P009 §69)

The fifteen events of §69 through the P03 notification engine, with the event's branding, delivery state and no personal data or credentials in logs. Transactional messages only; marketing stays with P11 and its own consent.

## Data

P009 §75 proposes logical tables and asks to adapt them.

| P009 | Here |
|---|---|
| `event_registration_settings` | Columns of the P06 event registration settings |
| `registration_forms`, `_versions`, `_fields`, `_templates` | `registration_forms`, `registration_form_versions` (fields and rules as validated JSON per version), `registration_form_templates` |
| `attendee_event_identities`, `attendee_profiles` | `attendee_identities` scoped by event (D-270); profile details live on the registration and the ticket holder |
| `event_registrations`, `registration_responses`, `registration_approvals` | `registrations`, `registration_answers`; approvals in the P04 engine |
| `attendee_assignments` | `ticket_holders` |
| `ticket_categories`, `ticket_category_versions` | Same |
| `inventory_pools`, `inventory_allocations`, `inventory_reservations`, `inventory_movements` | `inventory_pools`, `category_pools`, `holds`, `inventory_movements` |
| `event_waitlist_entries`, `waitlist_offers` | `waitlist_entries`, `waitlist_offers` |
| `orders`, `order_items`, `order_pricing_snapshots`, `order_status_history` | `orders`, `order_lines` (snapshot columns per line), `order_events` |
| `promotional_codes`, `promotional_code_redemptions` | `promotion_codes`, `promotion_redemptions` |
| `complimentary_allocations` | Same |
| `tickets`, `ticket_credentials`, `ticket_entitlements`, `ticket_status_history`, `ticket_transfers` | Same, with `ticket_events` for history |
| `ticket_artifacts`, `ticket_delivery_records` | `ticket_files`, `ticket_deliveries` |
| `attendee_import_jobs`, `attendee_import_results` | `imports`, `import_rows`, run by the job queue |
| `attendee_cleanup_jobs` | The P06 cleanup job and its counts |

Reused: workspaces, users, events, sessions, branding, memberships, roles and permissions, approvals, designs, entitlements, audit and notifications, as §75 asks.

Every tenant table has `tenant_id` with forced row-level security, and event links include it in the foreign key. Unique constraints carry the invariants of §76: one ticket per order line unit (a unit number), one redemption per order and code, one complimentary allocation per request key, one confirmation per order, no counter below zero. No foreign key leads from an order, ticket or audit record to an attendee identity (D-166).

## API (P009 §77)

The groups of §77 under `/api/v1/`: public registration and event-scoped verification under the public event address; organizer groups under the workspace and event. Every changing request takes an idempotency key; lists are paginated; public routes are rate limited per address, number and event; errors use the shared shape; generated types are committed.

## Contracts for later phases (P009 §78, §79)

- **Payments (P09):** an internal interface, not a public route. P09 receives order, event, tenant, currency, amount due, snapshot, hold and expiry, and booking contact reference; it reports initiated, confirmed, failed, reversed, refund requested, refund completed, late, duplicate and amount mismatch, each idempotent. Only a verified confirmation makes an order eligible.
- **Admission (P10):** P10 resolves a credential to ticket, version, event, status, entitlements, days, sessions, zones, validity window, revocation and usage policy, and consumes entitlements atomically. QR and manual code share one record and one counter.

Both are written as ADRs in P08-M1 and tested with fakes that exist only in tests.

## Milestones

P009 §85 in dependency order; the larger ones may take several pull requests. D-283 proposes a checkpoint with the owner after P08-M6, when a free registration works from link to pass.

| ID | Content | P009 | Done when |
|---|---|---|---|
| P08-M1 | Check of Phases 04 to 07; threat model for registration, inventory, credentials and exports; ADRs for identity scope, inventory, issuance, credential, payment and admission contracts; state diagrams; permission map; retention boundaries | 08.1; §2, §76, §78, §79, §92 | Every earlier ticketing rule agrees with P009 or is marked superseded |
| P08-M2 | Registration settings, field registry, form builder, conditional rules, versions, templates | 08.2; §5, §10 to §15 | A form with conditions renders from its version alone; the backend rejects what the browser would hide |
| P08-M3 | Public registration flow, entry channels, event-scoped verification with the P05 code engine, registration states, approvals, invitations | 08.2; §6 to §8, §16 to §20 | Every case of §86 and §87 passes against PostgreSQL |
| P08-M4 | Categories, sales windows, visibility, pools, holds, expiry, waitlists | 08.3; §21 to §30 | Every case of §88 passes, including parallel bookings for the last ticket |
| P08-M5 | Orders, references, group bookings, holders, pricing, promotion codes, complimentary tickets, Order 360 | 08.4; §31, §32, §38 to §45 | Every case of §89 passes |
| P08-M6 | Issuance, free tickets, credentials, manual codes, ticket states, entitlements, ticket and pass designs, delivery, attendee portal | 08.5; §46 to §58, §67, §68 | A free registration goes from the public page to a pass whose QR decodes; owner checkpoint (D-283) |
| P08-M7 | Attendee Book, Ticket Book, organizer-assisted and bulk registration, resend, reissue, transfer, amendments, cancellations, event cancellation and rescheduling | 08.5, 08.6; §33 to §37, §59 to §66 | Every case of §90 passes |
| P08-M8 | Settings, console, entitlements, permissions, audit, notifications, completion cleanup, reports and exports, payment and admission contracts | 08.7; §9, §69 to §74, §78 to §81 | No route works without its permission; exports contain no credential and resist formula injection |
| P08-M9 | Concurrency, security, mobile and regression tests, screenshots, documents, report, Phase 09 plan check | 08.8; §82 to §84, §86 to §91, §96 | Findings closed or recorded; work stops for approval |

Each milestone brings its own screens, tested at 320, 768 and 1280px, in both themes and by keyboard.

## Acceptance criteria

From P009 §95, made testable:

- **P08-A1** Forms are built from the registry, versioned, and checked by the backend with the same conditional rules; every submission names its version.
- **P08-A2** One number registers for several events, of one or several organizers, at the same time, and no organizer sees the others (§8).
- **P08-A3** Production registration verifies the number with a code, or stays closed with the reason shown; no bypass exists.
- **P08-A4** Approval and invitation registration issue nothing active before approval, and never by the submitter.
- **P08-A5** Under parallel requests, sales never exceed any pool or the event's capacity, no counter goes below zero, and a retried request reserves nothing more.
- **P08-A6** Holds expire by the server's clock, are released by the worker, and are refused at every later step once expired.
- **P08-A7** Confirmed prices never change; promotion codes are redeemed once and released with expired orders; no total is negative.
- **P08-A8** Exactly one ticket is issued per eligible unit, whatever the retries; paid orders issue nothing active before P09 verifies payment.
- **P08-A9** Credentials are unpredictable, contain no personal data, are stored only as hash and ciphertext, and never appear in logs, audit, designs, exports or messages.
- **P08-A10** Every exported ticket and pass decodes to its credential; the pass hides number and nationality by default.
- **P08-A11** Resend, reissue, transfer, amendment and cancellation follow their rules, keep history, and never change stock wrongly.
- **P08-A12** Completing an event removes its attendee identities and sessions and nothing of any other event, and keeps orders, tickets and audit.
- **P08-A13** Another workspace's or event's forms, registrations, attendees, orders, tickets and exports are never listed or opened through any route.
- **P08-A14** Every scenario of §86 to §91 has an automated test, or a recorded reason why not.
- **P08-A15** Every check of Phases 01 to 07 still passes; the public flow loads within the 150 KB budget.
- **P08-A16** The report covers §96, parts A to O, and names every blocked dependency (SMS, storage, hosting, legal review).

## Risks

| Risk | Response |
|---|---|
| Overselling or double issuance under load (R-031) | Constraints and locked counters in PostgreSQL; idempotency keys; parallel tests against a real database (§88) |
| A credential leaks through an artwork, export, log or message (R-032) | Credentials only in the issuance service and the ticket job; tests that search every output for them |
| The phase is too large and keeps growing (R-033) | Nine milestones; owner checkpoint after M6 (D-283); features from P11 and P15 accepted only through D-271 |
| Attendee personal data reaches people who should not see it (R-034) | Masking by permission; purpose-bound staff access; exports audited and escaped; minimal forms by default |
| SMS, storage, hosting or legal review arrive late | Development transports labelled as such; production stays closed; the report names each block |
