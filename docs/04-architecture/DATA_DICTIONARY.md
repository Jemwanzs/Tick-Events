# Data dictionary

**Status:** Conceptual, except the tables below. Column-level definitions are added with each migration.

## Tables that exist

| Table | Holds | Who can reach a row |
|---|---|---|
| `system_info` | One row with the product identifier, to prove connectivity | The application |
| `users` | First and last name, an optional display name, email (unique, ignoring case), when verified, `active` or `disabled`, and the person's language, IANA time zone and ISO 3166 country, each optional. Whether they have two-step sign-in, and whether it is a staff account; the second is never true without the first | That person; members of the open workspace; staff, for fellow staff |
| `user_passwords` | Argon2id hash. Apart from `users`, so that reading a person never brings it along | That person |
| `sessions` | Hash of the cookie's value, browser and system names, the device it was opened on, whether the browser keeps it after closing, start, last use (to the minute), when the person last confirmed who they are, and end. Deleted when ended | That person; the worker, to clear expired ones |
| `devices` | Browsers a person has signed in with: hash of the device cookie's value, an optional name the person gave it, browser and system names, first and last use. Not a hardware identifier. Forgotten after 180 days unused, with its sessions | That person; the worker, to clear unused ones |
| `email_changes` | A request to change a person's address: the old and new address, when asked and when confirmed. Kept 30 days, so that notices reach the right address | That person; the worker, to clear old ones |
| `user_factors` | The encrypted secret of a person's authenticator app, the name of its key, the last code used, and when it was turned on. While a new app is being set up, its secret too | That person |
| `recovery_codes` | Hashes of codes not used yet. Deleted when used | That person |
| `email_tokens` | Hash of a link's value, its purpose, the address change it confirms if any, and when it expires. Deleted when used | That person; the worker, to clear expired ones |
| `tenants` | Workspace name, version, and one of seven [states](../07-development/PHASE_03_PLAN.md#workspace-states-d-142). The database allows only the approved moves between them | Its members |
| `memberships` | Links a person to a tenant; `active`, `suspended` or `ended`; when they joined, were last active (to the hour) and left; a version for changes to their access; when they were last signed out of the workspace. Once ended, the name and address as they were then (GAP-047). One per person and tenant, never deleted. Never for a staff account | The tenant; the person for their own |
| `membership_roles` | A default role by name, or one of the workspace's own, with an optional end. What default roles allow is in code | The tenant; the person for their own |
| `membership_permissions` | One right given to one member without a role, with an optional end | The tenant |
| `roles` | Roles an organizer defined: name, description, `active` or `archived`, version. Never deleted | The tenant; the people who have them |
| `role_permissions` | What each of those roles allows | The tenant |
| `invitations` | An invited address, who sent it last, `pending`, `accepted` or `revoked`, when it was sent and when it ends, and the membership it led to. One open per address and tenant. No sender means Tick'Events sent it when staff set up the workspace (migration 0019); only the console functions can write one | The tenant |
| `invitation_roles` | The roles an invitation offers | The tenant |
| `invitation_links` | Hash of a link's value. Deleted when the invitation is accepted, withdrawn or sent again | The tenant; whoever holds the link, that one row |
| `ownership_offers` | Who offers ownership to whom, whether they stay an owner, `pending`, `accepted`, `declined` or `withdrawn`, and when it ends. One open per tenant | The tenant |
| `audit_events` | What was done in a workspace, by whom, to what, when and why. Nobody named as actor means the system | The tenant; add and read only |
| `account_events` | What happened to a person's account, such as a sign-in or a refused password, with the browser and system names | That person; add and read only |
| `staff_roles` | Which of the eight platform roles a staff account has. What they allow is in code. The application only reads it | That person |
| `platform_events` | What was done to the platform itself, by whom, to what, when and why. No actor means the command on the server | Staff; add as themselves and read only |
| `platform_settings` | One rule for the whole platform: key, value, version, who changed it last and when (D-189). Its history is in `platform_events` | Anyone reads; staff change, as themselves |
| `approval_requests` | A change waiting for someone else's approval: kind, target, the change, reason, who asked, state, who decided and when, whether no second person could, and when it may be approved alone and expires (ADR 0008). One open per target | Staff |
| `approval_actions` | Each step of a request: asked, approved, rejected, returned, sent again, taken back, expired, carried out or failed, with a note | Staff; add as themselves and read only |
| `rate_limits` | Attempts counted per rule and keyed hash, with any delay. Not personal data on its own | The application |
| `jobs` | Work to do: its kind, the person and workspace it is for, references, attempts, and a short code for the last failure. No secrets, addresses or message text | Anyone may add one for themselves; only the queue reads them |
| `currencies` | Currencies markets may offer: ISO 4217 `code`, `status` (enabled, disabled), `version`, who added and changed it. Not tenant data | Staff only (`acting_as_staff()`); migration 0021 |
| `languages` | Languages markets may offer: BCP 47 `tag`, `direction` (ltr, rtl), `translation` (planned, translating, reviewed), `status`, `version` | Staff only; 0021 |
| `markets` | One per country: `country` (ISO 3166-1), `status` (planned, internal_testing, pilot, active, restricted, suspended), defaults for currency, language and time zone, `calling_code`, three switches, `note`, `version`. Created planned with every switch off; paid events need publishing | Staff only; 0021 |
| `market_currencies`, `market_languages`, `market_timezones` | What each market offers; each default must be among them (deferred keys) | Staff only; 0021 |
| `market_prerequisites` | The launch checklist: `item`, `met`, `note`, who changed it and when | Staff only; 0021 |
| `integrations` | The platform's providers, one per `provider`, `category` and `environment` (sandbox, production): `markets` and `currencies` as the provider states them, `note`, `disabled`, `version`. Status is derived: disabled, configured (credentials in use) or available. Not tenant data | Staff only; 0022 |
| `integration_credentials` | Credentials of one entry: `fields` (names only), `state` (pending, active, replaced, revoked, withdrawn), `sealed` and `key_id` only while pending or active, then erased; who entered and ended them. The application login may write and erase `sealed` and `key_id` but not read them | Staff only; 0022 |
| `plans` | A plan's lasting `reference`, who made it and when it last changed. Its name and terms are in its versions. Not tenant data | Staff only; 0023 |
| `plan_versions` | One version of a plan: `number`, `state` (draft, published, retired, archived), `name`, `description`, `billing`, `trial_days`, `grace_days`, `markets`, `note`, `revision`, `effective_from`, and who published, retired and archived it. Terms cannot change once it leaves draft, and states move only forward; triggers enforce both. One draft and one published version per plan | Staff only; 0023 |
| `plan_prices` | One price of a version per `currency`: `base_amount` and `ticket_fee_amount` in minor units, `fee_basis_points`. Changes only while its version is a draft | Staff only; 0023 |
| `plan_entitlements` | What a version includes, by `key`: `included`, and `quantity` for a limit, or none for no limit. A key that is absent is not included. Changes only while its version is a draft | Staff only; 0023 |
| `tenant_subscriptions` | One workspace on one published plan version: `currency` (one of the version's prices, none for contract terms), `status` (the eight of P005 §18; only `trial`, `active` and `cancelled` are set before billing), `starts_at`, `trial_ends_at`, `renews_at` (recorded only), `ends_at`, `replaces` and `replaced_ends_at` (the one it took over from, of the same workspace, and its end before), `version`. Never deleted; staff change it only through `console_assign_plan` and `console_change_subscription` | `tenant_id`, forced; the workspace reads its own; 0024 |
| `feature_flags` | One switch for a feature (D-321): `key` (dotted lowercase words, 2 to 60 characters, fixed once made), `description` (up to 500 characters), `enabled` (the setting for everyone no rule names; off when made), `status` (active, stopped: off for everyone, retired: off for good and unchangeable), `version`, who made and last changed it. Every transaction may read it (D-322), so a description holds nothing confidential; only staff add or change it | Not tenant data; readable by all, changed by staff; 0025 |
| `feature_flag_rules` | A rule of a flag for a `plan` (by `plan_reference`, every version) or a `country` (in the market register): `enabled`, `effective_from`. One rule for each target; removed, never changed | Not tenant data; readable by all, changed by staff; 0025 |
| `workspace_feature_rules` | A rule of a flag for one workspace: `enabled`, `effective_from`. One for each workspace; staff add and remove it only through `console_add_workspace_feature_rule` and `console_remove_workspace_feature_rule` | `tenant_id`, forced; the workspace reads its own; 0025 |
| `commercial_adjustments` | A discount or commercial override (D-324): `reference` (2 to 40 uppercase letters, digits and hyphens, never reused), `description`, `applies` (subscription or ticket_fee), `basis_points` or `amount` in minor units, `currency` (required with an amount), `priority`, `stacks`, a target (`plan_reference`, `country`, `for_workspace`; never a country and a workspace together), `starts_at`, `ends_at`, `uses_limit`, `reason`, `status` (pending, approved, ended), `approval_id`, `approved_at`, `ended_at`, `ended_by`. Terms never change; the trigger allows only pending to approved and approved to ended, with the end brought forward | Platform; staff only; 0026 |
| `legal_documents` | A legal document of the platform (D-325): `reference` (2 to 60 lowercase letters, digits and hyphens), `kind` (eight kinds), `audience` (everyone, organizers, attendees), `country` (from `markets`, only and always for country terms). One for each kind, audience and country | Staff only; readable by all once a version is published (0028); 0027 |
| `legal_document_versions` | One version of a document: `number`, `state` (draft or published), `title`, `body` (plain text), `change_summary`, `acceptance` (none, account, workspace), `revision`; the review (`review_statement`, `reviewed_revision`, by and at, all set together); `effective_from` and who published it. One draft per document; a published row never changes, and none is deleted | Drafts: staff only. Published: readable by all (0028); 0027 |
| `legal_acceptances` | That one account accepted one published version (D-326): `user_id`, `version_id`, `way` (registration or prompt), `accepted_at`. Once per account and version; only a published version asking for account acceptance that has started; never changed or deleted | The person's own rows; staff read them; 0028 |
| `organizer_types` | What organizers say they are (D-327): `key` (never changes), `name` (unique ignoring case), `description`, `group` (individual, business, agency, organization), `status` (active or retired), `version` | Platform; staff only; 0029 |
| `verification_requirements` | What an organizer provides and a reviewer checks (D-327): `key` (never reused), `name`, `description`, `evidence` (document, detail, statement), conditions `organizer_type_id`, `country`, `plan_reference` (empty for any) and `applies_to` (all_events or paid_events), `status`, `retired_by`, `retired_at`. Never changed once added, except retiring, for good | Platform; staff only; 0029 |
| `verification_cases` | One verification case of a workspace (D-328): `tenant_id`, `number` (shown as V-12), the circumstances it was opened in (`organizer_type_id`, `country`, `plan_reference`, `sells_tickets`), `status` (not_required, not_submitted, pending_review, under_review, information_required, verified, rejected; expired is derived from `expires_at`), `assigned_to`, `submitted_at`, `decided_by`, `decided_at`, `expires_at` (verified only), `version`, `opened_by`, `opened_at`, `updated_at`. At most one open case per workspace (unique partial index) |
| `verification_case_requirements` | The requirements that applied when a case was opened: `case_id`, `tenant_id`, `requirement_id`. Never changed |
| `verification_case_steps` | Every step taken on a case, only ever added: `action` (opened, received, assigned, review_started, information_requested, verified, rejected), `from_status`, `to_status`, `assigned_to`, `reason` (up to 1,000), `evidence` (words, up to 2,000), `expires_at`, `taken_by`, `taken_at` |
| `support_cases` | A support case (D-329), owned by the person who opened it: `number` (shown as S-12), `requester_id`, `workspace_id` (optional; a workspace where the person had an active membership when opening), `category` (account_access, verification, commercial, technical, security, general), `subject` (up to 150), `priority` (low, normal, high, urgent; set by staff, new cases normal), `status` (open, assigned, in_progress, awaiting_customer, awaiting_internal_review, resolved, closed, reopened), `assigned_to`, `resolution` (up to 2,000; needed to resolve), `resolved_at`, `closed_at`, `version` | The person's own rows, no `tenant_id`; staff only through `console_*` functions; 0031 |
| `support_case_messages` | What the person and support wrote on a case: `case_id`, `author_id`, `from_staff`, `body` (up to 5,000), `sent_at`. Never changed or deleted | The person reads and adds to their own case's; 0031 |
| `support_case_notes` | Internal notes on a case: `case_id`, `author_id`, `body` (up to 5,000), `written_at`. The application login cannot read them at all | Staff only, through `console_*` functions; 0031 |
| `support_case_events` | Every step on a case, only ever added: `action` (opened, assigned, started, awaiting_customer, awaiting_review, resolved, reopened, closed, priority, replied), `from_status`, `to_status`, `assigned_to`, `from_priority`, `to_priority`, `reason` (up to 1,000), `taken_by`, `taken_at`. Never the text of a message | The person adds opened, replied and closed on their own case; staff through `console_*` functions; 0031 |
| `workspace_commercial_adjustments` | Links a discount for one workspace to that workspace, so it reads that discount alone. Staff add it only through `console_link_workspace_adjustment`, and the workspace's history gains the approval and the end through `console_record_workspace_adjustment` | `tenant_id`, forced; the workspace reads its own; 0026 |

Staff read workspace data only through named functions (ADR 0010, migration 0017): `console_tenants()`, `console_tenant_people(tenant)` and `console_tenant_owners(tenant)` return masked summaries, and `console_reveal_owner_email(tenant, owner, reason, …)` returns one owner's full address and writes its record in `platform_events` in the same transaction. `console_set_tenant_state(tenant, from, to, kind, reason, …)` (migration 0018, D-199) suspends a workspace or lifts its suspension, and nothing else; in the same transaction it writes `tenant.suspended` or `tenant.restored` to `platform_events`, `workspace.suspended` or `workspace.unsuspended` to the workspace's `audit_events` with no actor and no reason, and a `workspace.email` job for each active owner. `new_id()` makes the time-ordered ids of those rows. `console_create_tenant(…)` and `console_invite_tenant_owner(…)` (migration 0019, D-291) make a draft workspace and invite its owner, writing `tenant.created` or `tenant.owner_invited` to `platform_events` (with the form's `key` and the invitation, never the address), `workspace.created` and `invitation.sent` with no actor to `audit_events`, and a `workspace.email` job; `console_tenant_owner_invitation(tenant)` returns the open owner invitation, masked. Accounts (migration 0020, D-292): `console_users(address)` returns every account masked, or the one with that exact address; `console_user_memberships(person)` and `console_user_security(person)` its workspaces and its counts of sessions and passkeys; `console_reveal_user_email(person, reason, …)` its full address, writing `user.contact_revealed`. `console_set_user_status(person, from, to, reason, …)` moves an account that is not staff between `active` and `disabled` only, ending its sessions on the way to `disabled`, and `console_end_user_sessions(person, reason, …)` ends its sessions; each writes `user.restricted`, `user.restored` or `user.signed_out` to `platform_events`, `account.restricted`, `account.restored` or `session.ended_by_staff` to the person's `account_events`, and an `account.email` job. Subscriptions (migration 0024, D-305): `console_subscriptions(at)` lists every workspace with the subscription in force, `console_tenant_subscriptions(tenant)` one workspace's subscriptions, and `console_assign_plan(…)` and `console_change_subscription(…)` put a workspace on a published version, extend or end a trial or cancel, writing `subscription.*` with the staff member to `platform_events` and without a name to the workspace's `audit_events`. Each answers only inside a staff transaction, and the isolation test names each one. One more runs as the owner for the workspace as well (D-306): `workspace_entitlements(tenant, at)` returns the published terms of the subscription in force, for the workspace that asks about itself or for staff, and is how the entitlement service reads them. Feature flags (migration 0025, D-321): `console_workspace_feature_rules(flag)` lists the workspace rules of one flag or all, with the workspace's name and state, and `console_add_workspace_feature_rule(…)` and `console_remove_workspace_feature_rule(…)` add or remove one, writing `feature.workspace_rule_*` with the staff member to `platform_events` and without a name to the workspace's `audit_events`, after locking the workspace; a closed workspace takes no rule.

Before anyone is signed in, a transaction can look up one row in `users`, `sessions`, `email_tokens` or `invitation_links` by the exact address or hash it was given.

A disabled person, a suspended or ended membership, and a suspended or closed workspace each stop access at the next request. An archived workspace opens, and the database refuses every change in it. What members of a suspended workspace may still see is decided in P04.

## Entities

| Entity | Meaning | Owner module | Tenant-owned | Personal data |
|---|---|---|---|---|
| User | A person who can sign in | identity | No | Yes |
| Session, device | Sign-in session and known device | identity | No | Yes |
| Tenant | Organizer workspace | tenancy | Is the tenant | Business contact |
| Membership | A user's role in a tenant | tenancy | Yes | Link only |
| Event | Something people attend | events | Yes | No |
| Event occurrence | A date of a multi-day or recurring event | events | Yes | No |
| Venue | Physical or virtual place | events | Yes | No |
| Form, form version | Registration questions | events | Yes | No |
| Ticket category | Organizer-defined ticket type | ticketing | Yes | No |
| Order | A purchase of one or more tickets | ticketing | Yes | Buyer |
| Order item | Category, quantity and price at sale | ticketing | Yes | No |
| Stock hold | Temporary reservation | ticketing | Yes | No |
| Ticket | One entitlement to attend | ticketing | Yes | Link only |
| Attendee | The person assigned to a ticket | ticketing | Yes | Yes |
| Form answer | Attendee's answers | ticketing | Yes | Yes, possibly sensitive |
| Payment | A financial transaction for an order | payments | Yes | Masked payer reference |
| Provider event | Callback received | payments | After matching | Possibly; restricted |
| Refund | Returned money | payments | Yes | No |
| Ledger entry | Balanced accounting record | ledger | Yes | No |
| Settlement | Provider payout record | ledger | Yes | No |
| Gate, zone, session | Places and times of admission | access | Yes | No |
| Admission entitlement | Right to enter, with a count | access | Yes | No |
| Admission | One recorded scan and its result | access | Yes | Link only |
| Scanner device | Authorized device | access | Yes | Agent link |
| Plan, subscription, rate | Commercial terms | platform | Mixed | No |
| Audit entry | Who did what | core | Mixed | Actor |
| Outbox job | Work to do | core | Mixed | References only |

## The five records

| Record | Answers | Cardinality |
|---|---|---|
| Order | What was bought, by whom? | One buyer, many tickets |
| Payment | Was money received? | Many attempts for one order |
| Ticket | What right was granted? | One right |
| Attendee | Who may use it? | One current attendee per ticket |
| Admission | Was it used, when and where? | Many scans for one ticket |

## States (Proposed)

**Event.** The supplied sequence is: Draft, Pending Approval, Published, Registration Open, Ongoing, Completed, Closed, Archived, plus Sold Out, Postponed, Cancelled and Suspended (IMG-05). Some of these are decisions and others follow from time or stock. An event can be ongoing, sold out and open for registration together. Recommended split (D-212):

| Stored status, changed by people | Derived label, calculated |
|---|---|
| draft, pending_approval, published, postponed, suspended, cancelled, closed, archived | Registration open or closed, sold out, ongoing, completed |

Users still see every supplied label. The software avoids contradictory stored states. P007 §35 asks for five dimensions; D-179 keeps this split and stores stage, approval and publication separately, as the [Phase 06 plan](../07-development/PHASE_06_PLAN.md#states-and-transitions-d-179-d-180-p007-35-to-47) shows.

**Order:** draft → awaiting_payment → confirmed; or expired, cancelled. Refund status is derived from refunds.

**Payment:** created → pending → succeeded; or failed, cancelled, expired. `needs_review` holds mismatches for staff.

**Ticket:** reserved → active → void. A void reason records refund, cancellation, transfer or fraud.

**Refund:** requested → approved → processing → completed; or rejected, failed.

**Admission result:** see the [scan results](../05-functional-modules/ACCESS_CONTROL.md#scan-results).

Admission status is not stored on the ticket. It comes from the entitlement count and admission records.
