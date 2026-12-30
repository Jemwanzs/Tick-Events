# Phase 05 plan: self-service organizer onboarding and attendee identity

**Status:** Proposed 2026-12-18; not approved, not started. Requested by Development Prompt 006 (P006, [full text](../10-project-governance/prompts/P006.md)). It starts when the Phase 04 report is approved, as P006 §2 and §63 require, and P04-M9 checks this plan against what Phase 04 really delivered. Every section of P006 is mapped in the [prompt register](../10-project-governance/PROMPT_REGISTER.md#p006-section-map). Decisions D-158 to D-166 and D-237 to D-243 are open with it.

## Objective

Two separate journeys (P006 §3):

- **Organizers** register, describe themselves, choose a market and a plan, prove what their activities require, set up the workspace and team, and reach a dashboard that tells them what is left before they can sell.
- **Attendees** prove a mobile number for one event, with no password, email or permanent account. They may take part in any number of events at once, and lose access to each one when it is completed. Their temporary identity is deleted once no event needs it.

## Scope

**In:** organizer registration and the onboarding wizard on top of the accounts of P03; organizer types and their requirements; business details; market and plan choice from the P04 configuration; verification documents in private file storage, reviewed through the P04 queue; workspace address, branding and preferences; team invitations from P03-M9; the integration status view; checklist, activation status and dashboard; phone numbers; the one-time code engine and a text-message transport; the attendee identity model; the event completion contract; documents and tests.

**Out** (P006 §60): event creation and the Event Book (P06), public event pages and the marketplace (P07), the registration form builder, tickets and admission codes (P08), payment collection and provider connections (P09), scanning (P10), charging subscriptions (P12).

| Item | Belongs to | Why |
|---|---|---|
| Attendee event access, attendee sessions, completion and cleanup | P06, first milestone after the event lifecycle (D-158, recommended) | They name an event, and no event exists before P06. P006 §48 forbids fabricated relationships, and P006 §56 asks for the tests to be run again against real events anyway |
| Live text messages | When an SMS provider is approved (D-238) | Paid service. Until then codes go to a local folder, clearly labelled, and only in development |
| Accepting terms in production | When the texts exist (GAP-040) | The mechanism is built with legal documents in P04-M6 |

## What it needs first

| Needed | From | Without it |
|---|---|---|
| Accounts, two-step sign-in, invitations, workspace states | P03 (M4 to M9) | Nothing here can start |
| Markets, plans and versions, entitlements, verification queue, legal documents, integration registry, platform settings | P04 (M2 to M6) | No market or plan to choose; nothing to review documents |
| Object storage, with its cost (D-162, D-237, DEP-014) | Owner | No document or logo uploads; P05-M4 and the logo part of P05-M5 wait |
| A phone number library for Rust (D-160) | Owner, under the [dependency policy](DEPENDENCY_POLICY.md) | Numbers cannot be checked by the backend, which P006 §26 requires |
| An SMS provider (D-238, GAP-044) | Owner | Codes work only on a developer's computer |
| Hosting for the API and database (D-153) | Owner | Everything is built and tested, but nobody outside can use it |
| Legal review of attendee retention and deletion (D-242, GAP-046) | Counsel | The rules are built and tested with the proposed periods, and not switched on for real data |

## Design rules

1. **One identity per kind.** Organizers, their teams and platform staff are `users` (P03). Attendees are attendee identities (D-159). Neither ever becomes the other, and an attendee session can never open a workspace or the console, even when the same person has both (P006 §4, §49).
2. **One source for each fact.** Countries, currencies, plans, organizer types, requirements, legal documents and integrations come from the console's tables (P04). The onboarding screens have no lists or prices of their own (P006 §8, §11).
3. **The workspace is the draft.** Onboarding starts by creating a workspace in its existing Draft state, so that progress is saved, resumable on any device, and never left without an owner. Onboarding progress is its own record, apart from the workspace state (D-163, P006 §15, §21).
4. **Nothing is activated by the browser.** Activation is evaluated by the backend from the facts each time it is asked; no screen stores "ready" (P006 §21).
5. **Files are private.** Documents and logos live in object storage, are checked by content, and are reached only through short-lived links issued after an authorization check (D-162, P006 §13).
6. **A mobile number is not a key to everything.** It identifies an attendee for sign-in only. It is never an admission credential, never unique per ticket, and gives no view of other events (P006 §28 to §34, §46, §47).
7. **Deletion is planned, not cascaded.** Temporary identities are removed by an audited job that checks every other dependency in the same transaction. Business records never depend on them (D-166, P006 §36 to §38, §42).
8. **No extra infrastructure.** Jobs use the PostgreSQL queue (D-112), limits use the `limits` crate, encryption uses `ring` (D-157).

## Organizer onboarding

### The wizard (P006 §7)

| Step | Stored in | Required to finish onboarding |
|---|---|---|
| 1 Account | `users` (P03). An existing person signs in instead (P006 §6) | Yes, with a confirmed address |
| 2 Organizer type | The draft workspace. The first screen offers four groups (IMG-31); the exact type follows inside the group (D-164) | Yes |
| 3 Business details | `organizer_profiles`, fields required by the rules for type and market | Those the rules require |
| 4 Country and market | The workspace; only markets open for organizer registration are offered (P04-M4) | Yes |
| 5 Plan | A pending subscription record pointing to the plan version chosen (P04-M5). Nothing is charged | Where the market requires a plan |
| 6 Verification | A verification case of P04-M6 with its documents | Only what the rules require for the intended activities |
| 7 Workspace setup | Address, branding, preferences | No |
| 8 Team and integrations | Invitations (P03-M9); integration status from the registry | No |
| 9 Review | Nothing new: the activation evaluation is shown | – |

Every step saves on its own, can be left and resumed, and is validated by the backend. Optional steps never block what the workspace may already do (P006 §7).

### Organizer types and requirements (D-164)

Types, their groups, and the rules that turn type, country, plan and intended activity (free events, paid events) into required fields and documents are configuration in the console, added to P04-M6 (verification). The thirteen categories of P006 §8 are the starting list; none requires a company document for free events unless a rule says so (P006 §8, §9). A rule change applies to new submissions; a submitted case keeps the version it was judged by.

### Duplicate workspaces (P006 §9, §15)

- Creating a workspace carries a request key, so a retried request returns the same workspace.
- One person may hold up to the daily limit of drafts that already exists (ten a day, P03-M5).
- A registration number or tax number already held by another workspace in the same country does not block the second one, because agencies and branches exist; it marks the verification case for the reviewer.

### Workspace address (D-165)

`/o/{slug}`: 3 to 40 characters, lower-case letters, digits and single hyphens, not starting or ending with a hyphen, unique ignoring case, not on the reserved list (routes, product and brand names, words such as `admin`, `api`, `support`). Changing it is allowed until the first event is published, then only through support, so that shared links keep working. Custom domains wait (P006 §18).

### Branding and preferences (P006 §16, §17)

Branding is the organizer's own and is shown only on their pages, never in place of the Tick'Events logo or theme. Colours are checked for contrast against our surfaces when saved. Preferences hold the defaults that P06 reads when an event is created; P06 does not keep its own copy.

### Activation (P006 §21, §22, D-243)

Onboarding states: Not started, In progress, Awaiting verification, More information needed, Awaiting commercial activation, Ready, Completed, Restricted. They sit beside the workspace state of P03-M5 and never replace it.

The evaluation lists each requirement with its state and reason: confirmed address, owner present, business details, accepted legal documents, market open for the activity, plan eligible, verification decided, security requirements met, integrations needed for the activity. The checklist shows the mandatory items for this workspace only; its percentage counts those alone. "Create your first event" is shown as not available yet until P06.

### Dashboard (P006 §23)

Shows what exists: name, onboarding progress, verification state, plan, members, pending invitations, integration states, security state, recent activity, announcements. Event, ticket and money figures say "Not available yet" (P005 rule, P04 plan).

## Attendee identity

The full model, with the deletion matrix and the contract with P06, is in [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md). In short:

- **Phone numbers** are parsed and normalized to E.164 by the backend (D-160) and by the browser for display (libphonenumber-js, D-124). The country list comes from the markets of P04; the default country follows the event's market, never Kenya by default.
- **One-time codes** belong to a challenge bound to the number, the purpose and the event, expire, work once, and are stored only as a keyed hash. Limits per number, per network, per event and a platform-wide daily budget stop guessing and text-message pumping (D-161).
- **Text messages** go through a provider interface like email (P03-M3). Development writes them to `.local/sms`; production refuses that transport.
- **Attendee identities** hold a keyed hash of the number for lookup and the number itself encrypted. They have no name, email or password (D-159).
- **Event access, sessions, completion and cleanup** follow the contract in ATTENDEE_IDENTITY and are built in P06 if D-158 is approved as recommended.

## Data

P006 §48 lists possible tables and asks to reuse what exists.

| P006 | Here | Isolation |
|---|---|---|
| `organizer_onboarding_sessions`, `_steps`, `_checklists` | `onboarding`: one row per workspace with each step's state. The checklist is calculated, not stored | `tenant_id`, forced policies |
| `organizer_business_profiles` | `organizer_profiles` | `tenant_id` |
| `organizer_verification_documents` | `verification_documents`: the case of P04-M6, file key, type, size, checksum, state. The file is in object storage | `tenant_id`; reviewers through a named console path |
| `organizer_workspace_preferences` | `workspace_preferences` | `tenant_id` |
| `legal_document_acceptances` | `legal_acceptances` of P04-M6 | Own rows |
| `commercial_plan_versions`, `tenant_subscriptions`, `organizer_verification_cases` | Tables of P04-M5 and P04-M6; the cases are `verification_cases` with their requirements and steps (D-328) | Unchanged; P05-M4 adds the organizer's side to the same cases |
| `temporary_attendee_identities` | `attendee_identities` | Platform table; reached only through the attendee service |
| `attendee_otp_challenges` | `code_challenges`, shared by every purpose that sends a code | Platform table; no tenant reads it |
| `attendee_sessions`, `event_attendee_access`, `attendee_cleanup_jobs`, `_results` | P06, with the events table (D-158). Cleanup uses the existing job queue; results are counts | `tenant_id` and event |
| `retention_policy_configurations` | Platform settings of P04-M2, typed and with history | Platform |
| Organizer types and verification requirements, built in P04-M6 part 3a (D-327) | `organizer_types`, `verification_requirements` | Platform |

No foreign key leads from an order, ticket, payment or admission to an attendee identity (D-166).

## Milestones

P006 §53 in dependency order. Larger milestones may take more than one pull request.

| ID | Content | P006 | Done when |
|---|---|---|---|
| P05-M1 | Review of Phases 03 and 04; threat model for onboarding, uploads, codes and attendee identity; ADRs for attendee identity, object storage and phone numbers; documents reconciled | 05.1; §2, §58 | Every earlier attendee rule agrees with P006 or is marked superseded |
| P05-M2 | Organizer types and requirements from the console (P04-M6, D-327) offered in onboarding; the draft workspace as onboarding; steps 1 to 4; address; resume on another device | 05.2, market part of 05.3; §6 to §10, §15, §18 | A failed or repeated creation leaves exactly one complete workspace; a closed market is refused by the API |
| P05-M3 | Plan choice, entitlements, legal acceptance, activation prerequisites | 05.3; §11, §21 | Only published plan versions are offered; the version chosen is kept when the plan changes; nothing charges |
| P05-M4 | Object storage; verification documents; the case in the P04 queue; reviewer decisions shown to the organizer | 05.4; §12 to §14 | A file of the wrong type, size or content is refused; no document is reachable without a check; both sides read one case |
| P05-M5 | Branding with logo upload, preferences, team step, integration status | 05.4; §16, §17, §19, §20 | Another workspace's logo or settings are never returned; no integration shows as connected without proof |
| P05-M6 | Checklist, dashboard, activation evaluation, notifications, console view | 05.5; §21 to §23, §50 | The same facts give the same evaluation in the API, the dashboard and the console |
| P05-M7 | Phone numbers, code engine, text-message transport, attendee identities | 05.6; §24 to §27, §52 | Equal numbers in any form give one identity; every code test of §55 that needs no event passes |
| P05-M8 | Integration, security, privacy and regression tests, screenshots, report, Phase 06 plan with attendee access and cleanup | 05.8; §54 to §57, §62 | Findings closed or recorded; work stops for approval |

If D-158 is decided the other way, a milestone for event access, sessions and cleanup against test-only events goes between P05-M7 and P05-M8, and its routes stay off until P06.

Each milestone brings its own screens, tested at 320, 768 and 1280px, in both themes and by keyboard.

## Acceptance criteria

- **P05-A1** A new person and an existing person can each set up a workspace alone, and resume it on another device.
- **P05-A2** Markets, plans, organizer types and requirements shown are exactly those the console has opened; the API refuses others.
- **P05-A3** Creating a workspace is complete or absent, never partial, and a repeated request does not make a second one.
- **P05-A4** The plan version chosen is stored and survives later changes to the plan. Nothing is charged.
- **P05-A5** Verification documents are private, checked by content, and visible only to the owner side and authorized reviewers. Decisions appear on both sides from one record.
- **P05-A6** Activation is decided by the backend, and paid events cannot be enabled before their requirements are met.
- **P05-A7** Equivalent forms of a number give one attendee identity; codes are single use, expire, are limited and are never stored or logged readable.
- **P05-A8** An attendee identity cannot open a workspace or the console, and a person with both identities is never merged.
- **P05-A9** The contract for event access and cleanup is written, with its tests listed for P06, and no event table is invented.
- **P05-A10** Every check of Phases 01 to 04 still passes, and first-load JavaScript for visitors stays within 150 KB.
- **P05-A11** Every scenario of P006 §54 and §55 has an automated test or a recorded reason; those of §56 are listed for P06 with their reason.
- **P05-A12** The report covers P006 §62, parts A to M, and says plainly what is blocked by the SMS provider, storage, hosting and legal review.

## Risks

| Risk | Response |
|---|---|
| Text-message pumping runs up costs (R-021) | Limits per number, network and event; a daily budget for the platform; only countries opened in the market list; the provider's own country limits |
| A recycled number shows someone else's booking (R-022) | Access is per active event only; past records need the order's own link (D-240) |
| Cleanup removes an identity another event still needs, or leaves one behind (R-023) | One transaction with row locks; the access row's foreign key blocks a race; tests for every case of §56 in P06 |
| The phase is large and depends on all of P04 (R-024) | Eight milestones; P04-M9 checks this plan before it starts |
| Storage or SMS approval comes late | Milestones that need them are last in their group; the rest proceeds |
