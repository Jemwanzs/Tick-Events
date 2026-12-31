# Platform owner console (X05)

**Status:** Being built in P04. The frame, home page and audit log exist since P04-M1 at `/console`; approvals by a second person and the four platform settings (D-189) since P04-M2 part 1; the staff register and access history since part 2a; left out of the live site until the API is hosted (P03-A6). A separate console for authorized SyncScore administrators is Approved (P001 §10). Details are in the approved [Phase 04 plan](../07-development/PHASE_04_PLAN.md). Built in P04; extended in P05, P06, P09, P11, P12 and P13.

## Purpose

Lets SyncScore run the platform: tenants, plans, configuration, security, operational reporting and payment exceptions. It is not a way to browse customers' data.

## Functions

Requested in detail by Development Prompt 005; milestones are in [PHASE_04_PLAN](../07-development/PHASE_04_PLAN.md#milestones).

| Area | P04 | Later |
|---|---|---|
| Organizers | Register, Organizer 360, states, controlled creation, verification queue | Documents (P05), events (P06), sales (P09) |
| People | Register, restrict and restore, end sessions | |
| Staff | Register, invitations, roles, access history, approvals by a second person | |
| Commercial | Plans with versions, entitlements, subscription and discount records | Fees on orders (P09), charging and invoices (P12) |
| Configuration | Markets, currencies, languages, settings, feature flags, integration registry | Provider connections (P09, P11) |
| Operations | Support cases, announcements, banners, templates, system health | Payment exceptions (P09), other channels (P11), maintenance switches (P13) |
| Governance | Security centre, audit search, legal document versions | Monitoring and alerts (P13) |
| Reports | Counts of organizers, people and cases | Events (P06), platform revenue from the ledger (P12) |

## Navigation (D-152)

| Group | Items |
|---|---|
| Overview | Global Dashboard, Platform Analytics, Activity Centre |
| Business Management | Organizers & Tenants, Platform Users, Events Overview, Organizer Verification |
| Commercial Management | Plans & Pricing, Subscriptions, Billing & Invoices, Revenue Overview, Discounts & Promotions |
| Global Configuration | Countries & Markets, Currencies, Languages, Feature Management, Integrations |
| Operations | Support Centre, Communications, System Health, Operational Exceptions |
| Security & Governance | Security Centre, Platform Administrators, Roles & Permissions, Audit Logs, Compliance |
| Platform Settings | General Settings, Brand & Templates, Legal Documents, Maintenance, Developer & System Information |

An item appears only when its function is built and the person may use it. Since P04-M1 the real console uses these groups: today Overview (Home, for every staff role), Business Management, Commercial Management (Plans), Global Configuration and Security & Governance, each item for its own permission. The other items arrive with their milestones. The developer preview keeps the older groups of P003 §14 as a layout sample. The shell is dark with the platform logo, so it is never mistaken for a customer's workspace. Items keep stable `X05.*` ids. The backend enforces access, and the preview has no data.

## Access rules (Proposed)

1. Platform staff accounts are separate from organizer accounts, and multi-factor authentication is mandatory.
2. Attendee personal data is hidden by default.
3. Viewing it needs a reason and a support reference. Access is time-limited and audited.
4. Staff cannot sign in as a customer. Any future support view must be read-only, time-limited and visible to the tenant (D-217).
5. Suspending a tenant, changing rates and resolving money exceptions need a second approver. The full list, and what happens at once in an attack, is in the [plan](../07-development/PHASE_04_PLAN.md#approvals-d-147-d-148).
6. Nobody approves their own request. D-148 covers the time when SyncScore has only one approver.

## Suspending a tenant

Suspension can harm ticket holders of events already sold. Its effect is approved (D-227): stop new sales and publishing, keep passes and admission working, and review payouts with the provider. Legal advice is still needed before a real organizer is suspended (D-032).

**As built (P04-M3 part 2, D-199).** Organizer 360 offers "Suspend workspace" on an active or restricted workspace, to staff with `platform.tenants.suspend`, and "Lift suspension" on a suspended one, to staff with `platform.tenants.restore`. Each asks for a reason and a confirmed identity. Suspending also asks why:

| Kind | When | Applies |
|---|---|---|
| Security | To contain an attack, such as a workspace taken over | At once (D-147); the review afterwards is GAP-061 |
| Administrative | Any other reason | Once a second person approves the request |

Members lose access at their next request. Each active owner is emailed; the workspace's history says that Tick'Events suspended it or lifted the suspension, without the staff member's name or reason. Organizer 360 shows the kind and since when, and links to an open request. Nothing else changes: memberships, invitations and records stay as they were.

**What waits for other modules (P005 §9).** Today a workspace holds no events, tickets, refunds or settlements, so suspending it touches none. Each module that brings them must say, before it ships, what a suspended workspace keeps:

| Obligation | Rule to keep | Module |
|---|---|---|
| Upcoming events | Unpublished from discovery and sales; not cancelled by the suspension | P06 events, P07 discovery |
| Issued tickets and passes | Stay valid and scannable (D-227) | P08 tickets, P10 admission |
| Outstanding refunds | Still processed | P09 payments |
| Pending settlements | Held for review with the provider (D-227) | P09, P12 |
| Customer messages | Transactional messages about existing tickets still go out | P11 |

Restriction is built with the module whose limit it carries (D-290, approved): a commercial restriction with subscriptions (P12), a verification restriction with organizer verification (P05). Until then the console does not offer it.

## Setting up a workspace

P005 §10 asks for controlled creation by staff; public self-service onboarding comes in Phase 05.

**As built (P04-M3 part 3, D-291).** The tenant register offers "Set up a workspace" to staff with `platform.tenants.create`. It asks for the workspace's name, the future owner's address and a reason, and a confirmed identity.

| Rule | How it holds |
|---|---|
| No partial workspace (P04-A4) | One database function makes the workspace, the owner invitation, its email, the workspace's history and the record for staff together, or nothing |
| No shared password, no account picked by staff | The owner arrives only by invitation, and accepts with an account that has the address, confirmed, and two-step sign-in |
| No duplicate | A retry with the form's key returns the same workspace; the same name for an address that has not accepted yet is refused |
| Starting state | Always a draft; activation comes with verification (P05, D-243) |

While nobody has accepted, Organizer 360 shows "Waiting for its owner" with the masked address and when the invitation ends, and offers "Invite the owner again", to the same or a corrected address; the invitation before stops working. The workspace's history says that Tick'Events created it and invited its owner. Its list of invitations names Tick'Events as the sender. Organizer type, country and an initial configuration wait for markets (P04-M4), organizer profiles (P05) and plans (P04-M5). A draft nobody accepts stays a draft; staff close one when closing workspaces is built (a second person, D-147).

## Register of people

P005 §12 asks for a register of everyone on Tick'Events, kept apart from workspace membership.

**As built (P04-M3 part 4, D-292).** "Platform users" (`X05.people`) appears under Business management for `platform.users.read`.

| Rule | How it holds |
|---|---|
| Masked by default (P04-A6) | Addresses show as `a•••@example.com`; a full address needs `platform.users.reveal` and a reason, is recorded, and counts against 100 a day |
| No guessing addresses | A search containing `@` matches a whole address exactly |
| Identity apart from membership | The account's state (active or restricted) is shown and changed on its own; each workspace membership keeps its own state and role, and nothing here changes it |
| Restriction applies at once | Every session ends; sign-in answers as for a wrong password; the person is emailed and sees it in their own activity |
| Staff are changed under Staff | Restricting, restoring and signing out refuse a staff account (409 `STAFF_ACCOUNT`) |
| No impersonation, no secrets | Nothing shows a password, two-step secret or recovery code, and no function acts as the person |

Restricting needs `platform.users.restrict` (platform owner, super administrator, security administrator), a confirmed identity and a reason. Its review afterwards is GAP-061, as for security suspensions. Exports wait for D-293. Country filtering of the register waits for markets to be used by onboarding (P05).

## Countries and markets, currencies and languages

P005 §21 to §23. **As built (P04-M4 part 1, D-294).** A Global configuration group holds "Countries and markets" (`X05.markets`), "Currencies" (`X05.currencies`) and "Languages" (`X05.languages`), for `platform.markets.manage`.

| Rule | How it holds |
|---|---|
| No country open by default (P04-A10) | Nothing is seeded; a market is created planned with every switch off, which the database also requires |
| Technical readiness apart from permission to operate | Settings change at once; the state and switches change only through allowed moves, and opening waits for a second person |
| Decisions and prerequisites recorded | Every change needs a confirmed identity and a reason and appears in the market's history and the audit log; the seven-item checklist keeps who changed what |
| Decimal places per currency | Taken from ISO 4217 in `money.rs`; UGX 0, KWD 3 |
| No claim of translation | The languages page says listing a language does not translate the interface |
| Honest about effect | Every market page says markets limit nothing until onboarding and events read them |

## Integration registry

P005 §24 and §25. **As built (P04-M4 part 2, D-296).** "Integrations" (`X05.integrations`) joins the Global configuration group, for `platform.integrations.configure`.

| Rule | How it holds |
|---|---|
| Not connected merely because it is listed | Every page says nothing is connected or checked; the operational status reads "Not checked"; no status is shown in green |
| Sandbox apart from production | Each environment is its own entry, with its own credentials, labelled in its title |
| Secrets never displayed | Values are typed into password fields and sent once; the page shows the names of the fields, "Sealed. Never shown.", who entered them and since when |
| Changing credentials needs a second person | Entering credentials opens a request; the page shows that they wait, and links to it |
| Revocation | Applies at once with a reason, and erases the value |
| Audit history | Every change, with its reason, in the entry's activity and the audit log, naming fields only |

## Plans

P005 §14 to §16. **As built (P04-M5 part 1, D-304).** A Commercial group holds "Plans" (`X05.plans`), for `platform.plans.read`.

| Rule | How it holds |
|---|---|
| Historical terms never overwritten | A published version cannot change, in the API or the database; changing terms means starting a new draft, which copies the newest version |
| Not published automatically | A plan starts as a draft offered to nobody; publishing waits for a second person, and the page links to the request |
| Exact money | Amounts are entered and shown in the decimal places of their currency and sent as whole minor units; rates as percentages, sent as basis points |
| Honest about effect | Every plan page says nothing is charged yet; what a plan includes is answered by the entitlement service (part 2), which no module asks yet |
| Phones | Prices and entitlements are lists of facts, so a 320px screen shows every amount |
| Audit history | Every change, with its reason where one is needed, in the plan's activity and the audit log |
| Quotes (part 4a, D-323) | "Work out a quote" on a version prices a subscription and one ticket's fee from the one calculator, with a rounding rule the person chooses (none is chosen for them, D-219) and up to five what-if discounts; it keeps nothing |

## Subscriptions

P005 §16 and §18. **As built (P04-M5 part 2, D-305, D-306).** The Commercial group holds "Subscriptions" (`X05.subscriptions`), for `platform.subscriptions.manage`; Organizer 360 links to a workspace's plan for the same right.

| Rule | How it holds |
|---|---|
| No charges, renewals or collection | Every page says nothing is charged or renewed; a renewal date is recorded only, and no status moves by itself |
| No restriction from simulated payment statuses | Only trial, active and cancelled are set; a trial past its end stays in force and the page says nobody has decided |
| History of assignments | Rows are never deleted: a change of plan ends one and starts the next, named as replaced; every change is in the workspace's history and the platform's |
| Upgrades, downgrades and scheduled changes | One assignment, now or on a later day, with one change waiting at most; cancelling it before it starts gives the earlier plan its end back |
| One entitlement service | The page shows what the workspace's plan includes as the service answers it; without a plan, nothing is limited |
| Phones | Subscriptions and what they include are lists of facts, so a 320px screen shows every date and limit |

## Discounts

P005 §19. **As built (P04-M5 part 4b, D-324).** The Commercial group holds "Discounts" (`X05.discounts`), for `platform.discounts.request`; approvers with `platform.discounts.approve` reach each discount from its request.

| Rule | How it holds |
|---|---|
| No unauthorized discount | Asking and deciding are separate rights, and every discount waits for a second person, since no limit below which one could apply at once has been set. The register says so |
| Terms kept | Once asked, a discount's terms never change, in the API or the database. Ending it early only brings the end forward; to change one, end it and ask for another with a new reference |
| Never below zero | A fixed amount above the plan's published subscription price is refused when asked; the calculator refuses any result below zero |
| Honest about effect | Approved discounts in force feed quotes now; the page says nothing is charged and that orders and invoices, which would use up the most-uses figure, come later |
| Tenant isolation | A discount for one workspace appears in that workspace's history without a name; no workspace reads another's discounts or the register |
| Quotes | "Work out a quote" can include the approved discounts in force now for a plan, one workspace or one country, alongside what-if ones, and lists which it considered |
| Phones | The register is a list of cards at 320px, and the terms are a list of facts |

## Feature flags

P005 §17. **As built (P04-M5 part 3, D-321, D-322).** The Configuration group holds "Feature flags" (`X05.features`), for `platform.features.manage` (platform owner, super administrator, operations administrator). Each flag has a page with its rules and its activity.

| Rule | How it holds |
|---|---|
| Safe defaults | A new flag is off for everyone; an unknown key is off; a flag only switches a feature off or limits who has it |
| One order, no conflicts | Stopped or retired first, then the rule for the workspace, its plan, its country and the setting for everyone else (D-150). One rule for each target, refused when saved; a rule is removed, never changed |
| Not authorization | The flag service is check 4 of D-150 and answers only on or off with a reason; it never grants a permission, skips sign-in, crosses tenants or replaces a role check |
| Honest status | Each flag says whether any part of Tick'Events reads it. None does yet, so the register says switching one changes nothing anyone can see |
| Audit | Adding, changing, stopping, resuming and retiring a flag and adding or removing a rule need a reason and a confirmed identity, and are in the flag's activity and the audit log; a workspace rule is in the workspace's history too, without the staff member's name |
| Countries | Workspaces record no country until onboarding asks for one (P05), so a country rule applies to no workspace yet, and the form says so |
| Phones | The rules are a list of cards at 320px, and the sections are a select |

## Legal documents

P005 §32. **As built (P04-M6 parts 1 and 2, D-325, D-326).** The Platform group holds "Legal documents" (`X05.legal`), for `platform.legal.manage` (platform owner, compliance administrator). Each document has a page with its versions and activity, and each version a page with its facts, review and text.

| Rule | How it holds |
|---|---|
| Never overwritten | A published version never changes, in the API or the database, and none is deleted. A new draft copies the newest version; earlier ones stay readable as what applied until the next one started |
| Reviewed before publishing | Only a draft with a recorded review statement can be asked to publish, and the review covers that exact revision: any later edit clears it. Writing a draft, with AI or without, never makes it approved |
| Second person | Publishing is a `legal.publish` approval request; the request links to the version so the approver reads what they approve |
| Clear dates | A version applies from approval or from a later moment within a year, always after the one before it. Each version shows whether it is a draft, scheduled, in force or superseded |
| Acceptance (P04-M6 part 2, D-326) | A version accepted by an account is asked on the form that creates one and, once it comes into force, of every signed-in account that has not accepted it; a document for one country only of accounts in that country. Asking for a workspace waits for onboarding (P05). Each published version shows how many accounts accepted it, and a person's page lists what they accepted, how and when |
| Public | Published versions are readable by anyone at `/legal`, with the version in force, any coming one and earlier ones; drafts never leave the console |
| Audit | Every step needs a confirmed identity and is in the document's activity and the audit log; the text itself is never copied into the audit |
| Phones | The register and versions are cards at 320px, and the text wraps |

The texts themselves need legal advice (GAP-040); the tool writes none.

## Verification

P005 §11, P006 §8. **As built (P04-M6 part 3a, D-327).** The Platform group holds "Verification" (`X05.verification`), for `platform.verification.review`; changes need `platform.verification.approve` (both: platform owner, compliance administrator). The page has three sections: organizer types, requirements, and what applies. **Part 3b (D-328)** adds a fourth, first: the queue of cases, and a page for each case (`/console/verification/cases/{id}`).

| Rule | How it holds |
|---|---|
| One list | Types and requirements are configuration, entered by staff; no module keeps its own list. What applies is one function: every active requirement whose type, country, plan and ticket-selling conditions all match, an empty condition matching everyone |
| Free events | A requirement can be asked only of organizers who sell tickets, so nobody running a small free event is asked for company papers unless a rule says so |
| Versions | A requirement never changes once added; staff retire it, for good, and add another, so a case keeps exactly what it was judged by. The database allows nothing else |
| Types | A type keeps its key; its name, description and group can change, and it can be retired (offered to nobody new) and restored |
| Not regulatory approval | The page says that platform verification is not regulatory approval and is separate from a payment provider's own checks |
| Audit | Every change needs a reason and a confirmed identity, and is in the item's history and the audit log |
| Phones | The registers are cards at 320px; details, history and changes open from each row's menu, and the sections are a select |

**The queue (part 3b, D-328).** Each case shows its number (V-12) with the workspace, its status, the organizer type, when what applies was received and the reviewer. Filters: status (the eight of P005 §11) and reviewer (anyone, me, nobody); 50 a page.

| Rule | How it holds |
|---|---|
| One open case | A workspace has at most one case that is not submitted, pending review, under review or waiting for information; the database refuses a second |
| What it was judged by | Opening works out what applies from the circumstances given (type, country, plan, ticket selling) and keeps those requirements with the case; nothing applying makes it "not required" |
| Steps | Record what was received; assign a reviewer (or nobody); start the review (which assigns whoever starts if nobody has it); ask for more information; verify (with what was checked and an optional expiry at most five years ahead); reject. The case page offers only the steps the reader may take now |
| Deciding | Verify and reject need `platform.verification.approve`; every other step needs review. A step names the case version it saw, so a step on a changed case is refused |
| Evidence | Words only, up to 2,000 characters; never a document, password, full identity number or payment detail. Documents arrive in P05-M4 |
| Expiry | Expired is not stored: a verified case shows as expired once its expiry passes |
| Audit | Every step needs a confirmed identity and is kept on the case for good; it is in platform history, and, unnamed, in the workspace's own history as done by Tick'Events |
| Isolation | Staff reach cases only through named console functions; a workspace can read its own case (for P05-M4) and change nothing |

## Support

P005 §27. **As built (P04-M7 part 1, D-329).** An Operations group holds "Support" (`X05.support`), for `platform.support.manage` (platform owner, operations administrator, support administrator). The queue shows cases still needing work first; filters are status (or still needing work), subject, priority, agent (anyone, me, nobody) and words in the subject or a reference such as S-12; 50 a page. Each case has a page (`/console/support/{id}`) with its facts, the messages, internal notes, the steps it allows now and its history.

| Rule | How it holds |
|---|---|
| Whose case | A case belongs to the person who opened it, from their account (`/account/support`). It may name a workspace where they are an active member, whatever the workspace's state; the workspace's other members never see it |
| What staff see | The requester's name, and the workspace's name and state. Nothing else of the person or the workspace: support access to workspace data is deferred (P005 §28, D-217) |
| Replies and notes | A reply is read by the person, signed "Tick'Events support", never by a name. Internal notes are in their own table that the application login cannot read, and are marked on the page as never shown to the person |
| Steps | Start work (taking the case if nobody has it); change the agent (only staff who handle support, or nobody); wait for the person; ask for internal review; change the priority; resolve, with a resolution the person reads; reopen a resolved case; close, with a reason. Only the steps the status allows are offered, and the API refuses the rest. A step names the case version it saw |
| The person | Replies to an open or resolved case (a resolved case opens again; one waiting for them goes back to its agent), and closes it. A closed case takes no more messages |
| Email | A reply or a resolution sends the person an email naming the case (S-12) and linking to it, never the words |
| Limits | 10 new cases and 100 messages a day per person; messages and notes up to 5,000 characters, resolutions 2,000, reasons 1,000 |
| Audit | Every step, reply and note is in platform history without message text; routine steps need no fresh identity confirmation |
| Phones | The queue is cards at 320px with the filters behind a button; long messages keep their line breaks and wrap |

## First administrator

Created by a one-time command run by an authorized operator, never by a default password or an open sign-up page.

## Acceptance criteria

- A tenant owner receives 404 from every console endpoint.
- A platform staff member without multi-factor authentication cannot open the console.
- Opening attendee data without a reason is refused by the backend.
- Each action in the access rules has an audit record naming the actor, target, reason and time.
