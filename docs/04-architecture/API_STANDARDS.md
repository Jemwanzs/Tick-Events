# API standards

**Status:** Versioned, strongly typed API is Approved (P001 §4). Conventions are Proposed beyond what Phase 01 uses: health, system status, errors and request IDs. The generated contract is [openapi.json](../../backend/openapi.json).

## Shape

- REST-style JSON over HTTPS under `/api/v1`. Health endpoints are unversioned.
- The OpenAPI document is generated from Rust types. TypeScript types are generated from it. CI fails if the committed output is out of date.
- The API is private to Tick'Events clients until a public API is approved.

## Conventions

| Topic | Rule |
|---|---|
| Names | Plural nouns, kebab-case paths, camelCase fields |
| IDs | Opaque strings |
| Time | RFC 3339 in UTC; event resources also return their IANA timezone |
| Money | `{ "amount": 150000, "currency": "KES" }`, with the amount in minor units |
| Lists | Pages of 50. The next one is asked for with the id of the last item, as `before` (newest first) or `after`. A name or address is never a cursor |
| Filtering and sorting | Documented allow-list |
| Unknown request fields | Rejected |
| Nulls | Omitted unless null carries meaning |

KES 1,500.00 is `150000`. Currencies have different numbers of decimals, so clients never divide by 100 by assumption.

## Errors

Use the RFC 9457 problem format:

```json
{
  "type": "https://errors.tickevents.example/ticket-unavailable",
  "title": "Not enough tickets left",
  "status": 409,
  "code": "TICKET_UNAVAILABLE",
  "requestId": "01J…",
  "errors": [{ "field": "items[0].quantity", "code": "EXCEEDS_STOCK" }]
}
```

`type` is left out until there are error pages. `errors` names each field to correct, with a stable code such as `TOO_SHORT`. `code` is stable and translated by the client. The server always creates the request ID and ignores one sent by a caller. Responses never include stack traces, SQL or internal names.

| Status | Use |
|---|---|
| 400 / 422 | Malformed / fails validation |
| 401 / 403 | Not signed in, wrong credentials, or a code needed too (`SECOND_STEP_NEEDED`) / not permitted in own tenant, asked for by another site, or identity not confirmed lately (`NOT_CONFIRMED`), or deciding on one's own request (`OWN_REQUEST`) |
| 404 | Missing, or belongs to another tenant |
| 409 | Conflict, stale version (`STALE_VERSION`), an archived workspace, or idempotency key reused with different content. For approvals: a request already open for the same thing (`REQUEST_OPEN`), a request in the wrong state (`WRONG_REQUEST_STATE`) or past its time (`REQUEST_EXPIRED`), the single-approver wait not over (`STILL_WAITING`), or a target changed since the request (`TARGET_CHANGED`) |
| 429 | Rate limited, with `Retry-After` |
| 5xx | Server fault, with request ID |

A scan that denies entry is a successful request: 200 with a result code. It is a business answer, not an API error.

## Safe retries

`POST` requests that create orders, payments, refunds or admissions require an `Idempotency-Key`. The server stores the key, a hash of the request and the response, scoped to the tenant and user.

## Concurrent editing

Editable resources return a version. Updates send it back, and a mismatch returns 409. Event Studio autosave depends on this when two colleagues edit the same event.

## Authentication

Browser clients use a secure, HTTP-only session cookie plus cross-site request forgery protection (D-111): the cookie is `SameSite=Strict`, and every request under `/api` other than `GET` must carry the `Origin` of `WEB_ORIGIN`, or it gets 403 `ORIGIN_NOT_ALLOWED`. Tokens are not kept in browser storage. Webhook endpoints use the provider's own verification.

| Endpoint | Does |
|---|---|
| `POST /api/v1/registrations` | Creates an account. Always 202 for valid input |
| `POST /api/v1/email-verifications` | Sends another link. Always 202 |
| `POST /api/v1/email-verifications/confirm` | Confirms with the link and the password, and signs in |
| `POST /api/v1/password-resets` | Sends a link. Always 202 |
| `POST /api/v1/password-resets/confirm` | Sets a new password and ends every session |
| `POST /api/v1/sessions` | Signs in, with a code when two-step sign-in is on, and staying signed in if asked |
| `GET /api/v1/sessions` | Lists one's own open sessions, with their devices |
| `DELETE /api/v1/sessions` | Signs out everywhere, here included |
| `DELETE /api/v1/sessions/current`, `/others`, `/{id}` | Signs out here, everywhere else, or of one |
| `POST /api/v1/sessions/current/confirm` | Confirms identity with the password (and code) for 15 minutes |
| `GET`, `PUT /api/v1/account` | One's own address, names, language, time zone and country. `GET` also says whether the person is staff with a role now (`staff`), so the browser can offer the console; staff routes check again |
| `POST /api/v1/account/email`, `/email/confirm` | Asks for a new address (always 202), and confirms it with the link. Needs a confirmed identity |
| `PUT /api/v1/account/password` | Changes the password with the current one |
| `GET /api/v1/account/devices`; `PUT`, `DELETE …/devices/{id}` | Lists, names or forgets one's devices |
| `GET /api/v1/account/activity?before=` | One's recent account events, 50 at a time |
| `GET`, `POST`, `DELETE /api/v1/account/second-step`; `POST …/second-step/confirm` | Shows, prepares, turns off and turns on two-step sign-in |
| `POST /api/v1/account/recovery-codes` | Replaces the recovery codes |
| `POST /api/v1/passkey-sign-ins`, `/passkey-sign-ins/confirm` | Starts a passkey sign-in (options and a ceremony value) and finishes it. A refused key is 401 `PASSKEY_REFUSED` |
| `GET`, `POST /api/v1/account/passkeys`; `POST …/passkeys/confirm` | Lists one's passkeys, starts adding one, and saves it (201). Adding needs a confirmed identity |
| `PUT`, `DELETE /api/v1/account/passkeys/{id}` | Renames or removes one. Removing needs a confirmed identity |
| `POST /api/v1/sessions/current/passkey`, `…/passkey/confirm` | Confirms identity with a passkey for 15 minutes |

Workspaces (P03-M5). The last column is checked on every request; everyone outside the workspace gets 404.

| Endpoint | Does | Needs |
|---|---|---|
| `GET /api/v1/workspaces` | Lists one's own, with one's roles | Signed in |
| `POST /api/v1/workspaces` | Creates a draft that the caller owns. Ten a day | Signed in |
| `GET /api/v1/workspaces/{id}` | Opens one, with what the caller may do there | Member |
| `PUT /api/v1/workspaces/{id}` | Renames | `tenant.settings.update` |
| `GET …/roles` | Lists default and own roles | `tenant.roles.read` |
| `POST …/roles` | Adds a role | `tenant.roles.create` |
| `PUT …/roles/{roleId}` | Changes, archives or restores one | `tenant.roles.update` |
| `GET …/members/{membershipId}/access` | Shows a member's roles and rights | `tenant.roles.read` |
| `PUT …/members/{membershipId}/access` | Replaces them | `tenant.roles.assign` |
| `GET …/members` | The people, 50 at a time. `search`, `status`, `role`, `sort` (`name`, `joined`, `lastActive`) and `after` | `tenant.members.read` |
| `POST …/members/{membershipId}/suspend`, `/restore` | Keeps someone out for a while, and lets them in again | `tenant.members.suspend` |
| `POST …/members/{membershipId}/remove` | Ends a membership | `tenant.members.revoke` |
| `POST …/members/{membershipId}/sign-out` | The member must confirm who they are before they open this workspace again | `tenant.members.suspend` |
| `GET …/ownership` | The open offer of ownership, for owners and the member it was made to | Member |
| `POST …/ownership` | Offers ownership. Replaces an earlier offer | Owner |
| `POST …/ownership/{offerId}/accept` | Accepts it | The member it was made to |
| `DELETE …/ownership/{offerId}` | Takes it back, or declines it | Owner, or that member |
| `POST …/archive`, `/reopen`, `/close` | Changes the state. 409 `WRONG_STATE` where no such move exists | Owner |
| `GET …/security` | How many members have two-step sign-in, which every workspace requires (D-288) | `tenant.security.read` |
| `GET …/audit` | What happened, newest first, 50 at a time. `member` and `before` | `tenant.audit.read` |
| `POST …/leave` | Ends one's own. The last owner gets 409 `LAST_OWNER` | Membership |
| `GET …/invitations` | Invitations, newest first. `status` and `before` | `tenant.members.read` |
| `POST …/invitations` | Invites an address, offering roles | `tenant.members.invite` |
| `POST …/invitations/{invitationId}/resend`, `DELETE …/{invitationId}` | Sends it again with a new link; withdraws it | `tenant.members.invite` |
| `POST /api/v1/invitations/open` | What a link offers: workspace, invited address, end | The link |
| `POST /api/v1/invitations/accept` | Joins. 403 `OTHER_ADDRESS` for any other account, 403 `SECOND_STEP_REQUIRED` without two-step sign-in, 409 `ALREADY_MEMBER` | Signed in, and the link |

Any endpoint of a workspace, and creating one, can answer 403 `SECOND_STEP_REQUIRED` when the person has no two-step sign-in, which every workspace requires (D-288), and 403 `NOT_CONFIRMED`, when they were signed out of it. The client leads to the account's security page, or asks for the password, and tries again.

**Staff** (P03-M10). Everyone who is not staff gets 404, as for an address that does not exist.

| Endpoint | Does | Needs |
|---|---|---|
| `GET /api/v1/staff/access` | One's own platform roles and what they allow | Any staff role |
| `GET /api/v1/staff/audit` | What was done to the platform, newest first, 50 at a time. `before` | `platform.audit.read` |
| `GET /api/v1/staff/settings`, `PUT …/settings/{key}`, `GET …/settings/{key}/history` | Platform settings; a change that loosens a rule becomes a request | `platform.settings.manage` |
| `GET /api/v1/staff/approvals`, `GET …/approvals/{id}` and `POST …/{id}/approve`, `/reject`, `/return`, `/cancel`, `/resubmit`, `/carry-out` | Requests that a second person approves (ADR 0008) | Any staff role; deciding needs `platform.approvals.review` and the right of the request |
| `GET /api/v1/staff/members`, `GET …/members/{id}`, `GET …/members/{id}/history` | The staff register | `platform.staff.read` |
| `POST /api/v1/staff/members/{id}/roles` | Gives another member exactly these roles, with a reason. 200 with `outcome` `done`, or `requested` and a `requestId` when a role of D-193 changes. 409 `LAST_OWNER`, `REQUEST_OPEN` | `platform.staff.manage`, confirmed identity |
| `POST /api/v1/staff/members/{id}/suspend` | Suspends another member at once and ends their sessions, with a reason. 204; 409 `STALE_VERSION` if suspended already, `LAST_OWNER` | `platform.staff.manage`, confirmed identity |
| `POST /api/v1/staff/members/{id}/restore` | Ends a suspension, with a reason. 200 with `outcome` `done`, or `requested` for someone with a role of D-193 | `platform.staff.manage`, confirmed identity |
| `POST /api/v1/staff/members/{id}/end-sessions` | Signs another member out everywhere, with a reason. 204 | `platform.staff.manage`, confirmed identity |
| `GET /api/v1/staff/tenants` | The tenant register, 50 a page, owner addresses masked. `search`, `state`, `sort` (`name`, `created`, `lastActive`) and `page` | `platform.tenants.read` |
| `GET /api/v1/staff/tenants/{id}`, `GET …/tenants/{id}/history` | Organizer 360: the workspace, counts of who belongs, its owners masked; what staff did to it | `platform.tenants.read` |
| `POST /api/v1/staff/tenants/{id}/owner-email` | The full address of one active owner, with a reason that is recorded. 404 for anyone who is not an active owner there; 429 after 100 a day | `platform.users.reveal` |
| `POST /api/v1/staff/tenants/{id}/suspend` | Suspends an active or restricted workspace, with `kind` and a reason. 200 with `outcome` `done` for `security`, or `requested` and a `requestId` for `administrative`. 409 `STALE_VERSION` from any other state, `REQUEST_OPEN` while a request about it is open (D-199) | `platform.tenants.suspend`, confirmed identity |
| `POST /api/v1/staff/tenants/{id}/restore` | Lifts a suspension, with a reason. 204; 409 `STALE_VERSION` when it is not suspended | `platform.tenants.restore`, confirmed identity |
| `POST /api/v1/staff/tenants` | Sets up a draft workspace with `name`, the owner's `email`, a reason and a `key` the form makes once. 201 with its `id`; the same key again returns the same workspace. 422 `ALREADY_PENDING` on `name` when that address already has a workspace of that name to accept; 429 past the daily limits (D-291) | `platform.tenants.create`, confirmed identity |
| `POST /api/v1/staff/tenants/{id}/owner-invitation` | Invites the owner of a workspace staff set up again, to the same or a corrected address, with a reason. 204; 409 `STALE_VERSION` when it is not a draft waiting for its owner | `platform.tenants.create`, confirmed identity |
| `GET /api/v1/staff/people` | The register of people, 50 a page, addresses masked. `search` (part of a name, or a whole address matched exactly), `state` (`active`, `restricted`), `staff` (`true`, `false`), `sort` (`name`, `registered`, `lastActive`) and `page`. 422 on `state` or `sort` it does not know (D-292) | `platform.users.read` |
| `GET /api/v1/staff/people/{id}`, `GET …/people/{id}/history` | One account: its own state apart from its workspace memberships, open sessions and passkeys; what staff did to it | `platform.users.read` |
| `POST /api/v1/staff/people/{id}/email` | The account's full address, with a reason that is recorded. 429 after 100 a day, shared with owner addresses | `platform.users.read` and `platform.users.reveal` |
| `POST /api/v1/staff/people/{id}/restrict` | Restricts an active account at once and ends its sessions, with a reason. 200 with `sessions` ended; 409 `STALE_VERSION` when it is not active, `STAFF_ACCOUNT` for staff | `platform.users.restrict`, confirmed identity |
| `POST /api/v1/staff/people/{id}/restore` | Restores a restricted account, with a reason. 204; 409 `STALE_VERSION` when it is not restricted, `STAFF_ACCOUNT` | `platform.users.restrict`, confirmed identity |
| `POST /api/v1/staff/people/{id}/sign-out` | Signs an account out everywhere, with a reason; nothing else changes. 200 with `sessions` ended; 409 `STAFF_ACCOUNT` | `platform.users.restrict`, confirmed identity |
| `GET /api/v1/staff/currencies` | The currency register, and `known`: every ISO 4217 code that may be added | `platform.markets.manage` |
| `POST /api/v1/staff/currencies` | Adds a currency by `code`, with a reason. 201 with its `id`; 422 `ALREADY_EXISTS` or `UNKNOWN` | `platform.markets.manage` |
| `POST /api/v1/staff/currencies/{id}/status` | Enables or disables it, with `version` and a reason. 204; 409 `IN_USE` when a market offers it | `platform.markets.manage` |
| `GET /api/v1/staff/languages`, `POST /api/v1/staff/languages`, `PUT /api/v1/staff/languages/{id}` | The language register; adding one by BCP 47 `tag` with direction and translation state; changing those or its status. 409 `IN_USE` as for currencies | `platform.markets.manage` |
| `GET /api/v1/staff/markets`, `POST /api/v1/staff/markets` | The markets; preparing a country with its `settings` and a reason. It starts planned, every switch off | `platform.markets.manage` |
| `GET /api/v1/staff/markets/{id}`, `PUT /api/v1/staff/markets/{id}` | One market with its checklist, the `moves` allowed from its state and an open `requestId`; changing its settings with `version` | `platform.markets.manage` |
| `POST /api/v1/staff/markets/{id}/state` | A state and the three switches, with `version` and a reason. 200 with `outcome` `done`, or `requested` and a `requestId` when it opens the market further, which also needs `platform.markets.activate` | `platform.markets.manage` |
| `PUT /api/v1/staff/markets/{id}/prerequisites/{item}` | Marks a checklist item met or not, with a note. 204 | `platform.markets.manage` |
| `GET …/currencies/{id}/history`, `…/languages/{id}/history`, `…/markets/{id}/history` | What was done to one entry, newest first | `platform.markets.manage` |
| `GET /api/v1/staff/integrations`, `POST /api/v1/staff/integrations` | The integration register with its `categories` and `environments`; adding a provider with `settings` and a reason. 201 with its `id`; 422 `ALREADY_EXISTS` for the same provider, category and environment | `platform.integrations.configure` |
| `GET /api/v1/staff/integrations/{id}`, `PUT /api/v1/staff/integrations/{id}` | One entry, its `credential` and any `waiting` credentials named by their fields, and an open `requestId`; changing its settings with `version` | `platform.integrations.configure` |
| `POST /api/v1/staff/integrations/{id}/state` | Disables or enables it at once, with `version` and a reason. 204 | `platform.integrations.configure` |
| `POST /api/v1/staff/integrations/{id}/credentials` | New credentials as named `fields`, with `version` and a reason. Sealed on arrival; 200 with `outcome` `requested` and a `requestId`; 409 `REQUEST_OPEN`. No answer ever repeats a value | `platform.integrations.configure` |
| `POST /api/v1/staff/integrations/{id}/credentials/revoke` | Erases the credentials in use at once, with `version` and a reason. 204; 422 `NONE` when there are none | `platform.integrations.configure` |
| `GET /api/v1/staff/integrations/{id}/history` | What was done to one entry, newest first, naming credentials by their fields | `platform.integrations.configure` |
| `GET /api/v1/staff/invitations` | Invitations to the staff, newest first. `before` | `platform.staff.read` |
| `POST /api/v1/staff/invitations` | Invites an address with roles and a reason. 201 with `outcome` `sent`, or `requested` and a `requestId` for a role that needs a second person | `platform.staff.manage`, confirmed identity |
| `POST /api/v1/staff/invitations/{id}/resend`, `/withdraw` | Sends a waiting invitation again with a new link; withdraws it. 409 `STALE_VERSION` once it is no longer waiting | `platform.staff.manage` |
| `POST /api/v1/staff-invitations/open` | What a link offers: address, roles, end. 422 `LINK_NOT_VALID` | The link |
| `POST /api/v1/staff-invitations/accept` | Joins the staff. 403 `OTHER_ADDRESS`, 403 `SECOND_STEP_REQUIRED`, 409 `WORKSPACE_ACCOUNT` for an account that belongs or belonged to a workspace, 409 `STAFF_ACCOUNT` | Signed in, and the link |

A staff account gets 409 `STAFF_ACCOUNT` when it would create or join a workspace, or turn two-step sign-in off.

A test lists every endpoint with who may use it, and fails for one that is missing. Add new ones there (`workspaces.rs`).

The rules behind them are in [SECURITY_ARCHITECTURE](../06-security-and-compliance/SECURITY_ARCHITECTURE.md#how-accounts-work-p03-m4).

## Tenant context

Organizer routes name the workspace: `/api/v1/workspaces/{workspaceId}/events`. The backend checks membership on every request. The value in the URL selects a tenant; it never grants access.

## Versioning

Additive changes stay in `v1`. Breaking changes need a new version and a notice period. Installed scanner apps may lag behind, so the API reports a minimum supported client version.

## Health

| Endpoint | Meaning |
|---|---|
| `GET /health/live` | The process is running |
| `GET /health/ready` | The database is reachable and the schema is current |

| `GET /api/v1/status` | Public: the service can handle requests. Answers `{"status":"available"}`, or 503 with the usual error body |
| `GET /api/v1/system/status` | Developer detail, read from the database. Does not exist in production |

The first three show no versions, host names or causes to the public. Causes go to the log, under the request ID. The health addresses are for the host only; the web server does not pass them on. The OpenAPI document is a file in the repository and is not served.
