# Roles and permissions

**Status:** Role-based access with fine-grained permissions is Approved (P001 §12), as are the ten default roles and their matrix (D-028, D-139), approvals (D-029), custom roles (D-138) and eight platform roles (D-140, D-146). Tenant roles (P03-M5) and the rights about members (P03-M9) are Implemented in the API. The platform roles exist with one right so far (P03-M10); P04 adds the rest.

## Model

- **Permissions** are small, named actions, such as `events.publish`. Code checks permissions, never role names.
- **Roles** are sets of permissions. A member may hold several. Their permissions add up; nothing takes away. What no role grants is refused.
- **Scope** limits a role to the whole workspace, chosen events, or chosen gates.
- **Grants** belong to a membership, so one person can hold different roles in different tenants.

## Permission names

`area.object.action`, in lower case. A name exists only once something checks it (P004 §22); the database refuses any other.

| State | Names |
|---|---|
| In use | `tenant.settings.update`; `tenant.roles.read`, `.create`, `.update`, `.assign` (P03-M5); `tenant.members.read`, `.invite`, `.suspend` (restoring too), `.revoke`; `tenant.audit.read`; `tenant.security.read` (P03-M9; `.update` removed with the setting it changed, D-288). For staff: `platform.audit.read` (P03-M10); `platform.approvals.review`, `platform.settings.manage`, `platform.staff.read` and `platform.staff.manage` (P04-M2) |
| Reserved for later phases | `tenant.settings.read`, `events.*` (named in the [Phase 06 plan](../07-development/PHASE_06_PLAN.md#teams-and-permissions-d-181-p007-33-55)), `tickets.*`, `attendees.*`, `payments.*`, `admission.*`, `reports.*`. For staff, the other `platform.*` names of P005 §41, in P04 |

## Default tenant roles

What each role is for. Today only the first two rows and the audit log exist, so every role except owner and administrator can open the workspace and nothing more. The other rows take effect with the phase that builds them.

| Permission area | Owner | Administrator | Event manager | Finance | Marketing | Event operations | Support | Admission supervisor | Scanner agent | Auditor |
|---|---|---|---|---|---|---|---|---|---|---|
| Workspace settings | Full | Full | – | – | – | – | – | – | – | – |
| Members and roles | Full | Below own level | – | – | – | – | – | – | – | – |
| Security settings | Full | Full | – | – | – | – | – | – | – | – |
| Hand over, archive, reopen, close | Yes | – | – | – | – | – | – | – | – | – |
| Create and edit events | Full | Full | Assigned | – | – | – | – | – | – | – |
| Publish events | Yes | Yes | Assigned | – | – | – | – | – | – | – |
| Design and pages | Full | Full | Assigned | – | Edit | – | – | – | – | – |
| Orders and tickets | Full | Full | Assigned | View | – | – | View, resend | – | – | View |
| Attendee personal data | View | View | Assigned | – | – | Assigned | View | – | Name at scan | – |
| Export personal data | Yes | Grantable | Grantable | – | – | – | – | – | – | – |
| Request refund | Yes | Yes | Yes | Yes | – | – | Yes | – | – | – |
| Approve requests, such as refunds | Yes | Yes | – | Refunds | – | – | – | – | – | – |
| Payment connection, payout details | Yes | – | – | View | – | – | – | – | – | – |
| Finance and reconciliation | Full | View | – | Full | – | – | – | – | – | – |
| Gates and agents | Full | Full | Assigned | – | – | – | – | Assigned | – | – |
| Scan | Yes | Yes | Assigned | – | – | – | – | Assigned | Assigned | – |
| Override | – | – | – | – | – | – | – | Assigned | – | – |
| Audit log | View | View | Assigned | View money | – | – | – | – | – | – |
| Billing | Full | View | – | View | – | – | – | – | – | – |

Owners and administrators do not get override by default. They can assign themselves a supervisor role for an event, which leaves a record.

## How rights are worked out

1. A member's rights are the union of their default roles, the workspace's own roles and single rights given to them alone. Each may have an end.
2. An archived role and anything past its end give nothing.
3. Every request loads them again, in the transaction that does the work (`Workspaces::open`). A change therefore counts from the next request.
4. Limits to one event or gate arrive with events (P06) and gates (P10). They will narrow a role and never widen it.

## Who may change them

Implemented in P03-M5 and P03-M9, each with a test that fails when the rule is removed.

| Rule | Detail |
|---|---|
| Not more than one's own | Giving needs every right involved, and for at least as long. Taking away needs the same rights |
| Roles outlive their author | Writing a role needs each right in it, old and new, without an end |
| Administrators | Only an owner makes, changes or removes one |
| One's own access | Only an owner may change their own, and never their ownership |
| Ownership | Never given or taken with other rights. An owner offers it and the member accepts, both with a confirmed identity (D-169). A workspace always keeps an owner |
| Inviting | An invitation offers only what its sender could give to a member, when it is sent and again when someone joins with it |
| Suspending, restoring, signing out, removing | Needs everything the member may do. Only an owner does it to an administrator, nobody to an owner (D-168), and nobody to themselves |
| Leaving | Anyone, with a confirmed identity, except the last owner |
| Two people at once | The second change is refused and must look again |
| The workspace's own roles | At most 50. A name is free of any default role's name. Archiving replaces deleting, so history stays readable |

A phase that adds a right to a default role gives it to everyone who already has that role. Its plan must say who is affected.

## Who approves

Approved (D-029). Single rights for one member are built (P03-M5); the approval rights themselves arrive with the first feature that needs one.

- Owners and admins approve by default. Finance also approves refunds.
- An owner or admin can give approval to any other member, for all requests or one kind, and take it away again. It is a grant on the membership, so it ends with the membership and leaves an audit record.
- Rules 1 and 2 below still apply: people give only what they hold, and nobody approves their own request.
- The same holds for other responsibilities, such as reviewing: they are assigned to people in the system, never written into code as a name.

## Platform roles

Approved (D-140, D-146); built in P03-M10. `platform.audit.read` belongs to the owner, the security administrator and the auditor (D-176). The other permissions are mapped below (D-287, approved D-036). The first owner is appointed on the [server](SECURITY_ARCHITECTURE.md#platform-staff-p03-m10); everyone after that is invited in the console (P04-M2, D-192).

| Role | Purpose |
|---|---|
| Platform owner | Governs the platform and appoints the others. The last one cannot be removed |
| Platform super administrator | Staff, configuration, workspace status |
| Platform operations administrator | Health, jobs, workspace support without personal data |
| Platform security administrator | Audit, incidents, access reviews |
| Platform finance administrator | Plans, rates, billing, payment exceptions |
| Platform support administrator | Support cases. Any access to a workspace is limited in time, has a reason and is visible to it (D-217) |
| Platform compliance administrator | Organizer verification and legal documents, without money or security settings |
| Platform auditor | Reads, changes nothing |

Platform roles and tenant roles never mix in one account; the database refuses it.

### Platform permissions (D-287)

The names of P005 §41, in the form already used (`area.object.action`), with the four that §13, §25 and §32 to §34 also need: `platform.staff.read`, `platform.staff.manage`, `platform.legal.manage` and `platform.health.read`, and `platform.users.reveal` for P04-A6. Approved 2026-12-24 (D-036). Following the rule of P03-M10, a permission enters the code only when a route checks it, in the milestone named. Built so far: `platform.audit.read`, `platform.approvals.review`, `platform.settings.manage`, `platform.staff.read` and `platform.staff.manage` (P04-M2), `platform.tenants.read` and `platform.users.reveal` (P04-M3 part 1, D-198), `platform.tenants.suspend` and `platform.tenants.restore` (part 2, D-199), `platform.tenants.create` (part 3, D-291), `platform.users.read` and `platform.users.restrict`, and `platform.users.reveal` for any account (part 4, D-292), `platform.markets.manage` and `platform.markets.activate` (P04-M4 part 1, D-294) `platform.integrations.configure` (part 2, D-296), and `platform.plans.read`, `platform.plans.create` and `platform.plans.publish` (P04-M5 part 1, D-304), and `platform.verification.review` and `platform.verification.approve` (P04-M6 part 3a, D-327). A security suspension applies at once, to contain an attack (D-147); an administrative one needs a second person. `platform.tenants.restrict` comes with P05 and P12 (D-290). Deciding on a request needs `platform.approvals.review` and also the permission of what the request would do. "Second person" means the action is a request (ADR 0008).

Columns: O owner, Su super administrator, Op operations, Se security, F finance, Sp support, C compliance, A auditor.

| Permission | O | Su | Op | Se | F | Sp | C | A | Milestone |
|---|---|---|---|---|---|---|---|---|---|
| `platform.dashboard.read` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | M8 |
| `platform.analytics.read` | ✓ | ✓ | | | ✓ | | | ✓ | M8 |
| `platform.audit.read` (approved, D-176) | ✓ | | | ✓ | | | | ✓ | Built |
| `platform.approvals.review` | ✓ | ✓ | | ✓ | ✓ | | ✓ | | Built (M2) |
| `platform.settings.manage` | ✓ | ✓ | | | | | | | Built (M2) |
| `platform.staff.read` | ✓ | ✓ | | ✓ | | | | ✓ | Built (M2) |
| `platform.staff.manage` (owner, super administrator and security administrator roles: second person, D-193) | ✓ | ✓ | | | | | | | Built (M2: invitations, role changes, suspension, ending sessions) |
| `platform.tenants.read` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | Built (M3 part 1) |
| `platform.tenants.create` | ✓ | ✓ | | | | | | | Built (M3) |
| `platform.tenants.restrict` | ✓ | ✓ | | ✓ | | | | | M3 |
| `platform.tenants.suspend` (second person; security at once) | ✓ | ✓ | | | | | | | Built (M3) |
| `platform.tenants.restore` | ✓ | ✓ | | | | | | | Built (M3) |
| `platform.users.read` (masked) | ✓ | ✓ | | ✓ | | ✓ | | ✓ | Built (M3 part 4) |
| `platform.users.reveal` (with a reason) | ✓ | | | ✓ | | ✓ | | | Built (M3 part 1: workspace owners; part 4: any account) |
| `platform.users.restrict` | ✓ | ✓ | | ✓ | | | | | Built (M3 part 4: not staff accounts) |
| `platform.markets.manage` | ✓ | ✓ | | | | | | | Built (M4 part 1: read and change markets, currencies and languages; close a market) |
| `platform.markets.activate` (second person) | ✓ | ✓ | | | | | | | Built (M4 part 1: opening a market further, D-294) |
| `platform.integrations.configure` (credentials: second person) | ✓ | ✓ | | | | | | | Built (M4 part 2: read and change the integration registry, revoke credentials at once; new credentials wait for a second person, D-296) |
| `platform.plans.read` | ✓ | ✓ | | | ✓ | ✓ | | ✓ | Built (M5 part 1) |
| `platform.plans.create` | ✓ | | | | ✓ | | | | Built (M5 part 1: plans and their drafts) |
| `platform.plans.publish` (second person) | ✓ | | | | ✓ | | | | Built (M5 part 1: publishing waits for a second person; retiring and archiving at once, D-304) |
| `platform.subscriptions.manage` | ✓ | | | | ✓ | | | | Built (M5 part 2: read and change which plan each workspace is on, at once, with a reason, D-305) |
| `platform.discounts.request` | ✓ | | | | ✓ | | | | Built (M5 part 4b: read the discount register, ask for a discount, end one early, include approved discounts in quotes, D-324) |
| `platform.discounts.approve` (decides `discount.grant` requests) | ✓ | | | | ✓ | | | | Built (M5 part 4b: read the register and decide whether a discount goes into force; every discount needs a second person, D-324) |
| `platform.features.manage` | ✓ | ✓ | ✓ | | | | | | Built (M5 part 3: read and change feature flags and their rules, at once, with a reason, D-321) |
| `platform.verification.review` | ✓ | | | | | | ✓ | | Built (M6 part 3a: read organizer types and verification requirements, and what applies, D-327; part 3b: read the queue and cases, open cases, record what was received, assign, start a review and ask for information, D-328) |
| `platform.verification.approve` | ✓ | | | | | | ✓ | | Built (M6 part 3a: add and change organizer types, add and retire requirements, at once, with a reason, D-327; part 3b: verify and reject cases, at once, with a reason, D-328) |
| `platform.legal.manage` (publishing: second person) | ✓ | | | | | | ✓ | | Built (M6 part 1: the register of legal documents, drafts, recording a review, and asking for and deciding `legal.publish` requests; D-325) |
| `platform.support.manage` | ✓ | | ✓ | | | ✓ | | | Built (M7 part 1: read the support queue and cases with their internal notes, assign, reply, note, change priority, resolve, reopen and close, D-329; no access to workspace data, which needs its own decision under D-217) |
| `platform.communications.publish` (broad notices: second person) | ✓ | ✓ | ✓ | | | | | | M7 |
| `platform.security.read` | ✓ | | | ✓ | | | | ✓ | M8 |
| `platform.security.respond` | ✓ | | | ✓ | | | | | M8 |
| `platform.health.read` | ✓ | ✓ | ✓ | ✓ | | | | | M8 |

Approving needs `platform.approvals.review` and the permission of the action itself, so a finance administrator approves prices and not suspensions.

## Rules

1. A user cannot grant a permission they do not hold.
2. A user cannot approve their own request.
3. The last owner cannot be removed or demoted.
4. Ownership transfer requires re-confirmation by both people.
5. Temporary staff access ends on a date.
6. Permission changes take effect on the next request.
7. The interface hides what a user cannot do, and the backend refuses it regardless.

## Maker-checker candidates

Refunds above a threshold; payout detail changes; rate and fee changes; manual payment resolution; tenant suspension; bulk voiding; export of large attendee lists. Admins approve by default (D-029). Thresholds and what one-person workspaces do are open (D-207). A single owner cannot supply a second approver, so they may need a delay plus multi-factor confirmation instead.
