# Roles and permissions

**Status:** Role-based access with fine-grained permissions is Approved (P001 §12). The default tenant roles and their matrix are Approved (D-231, D-028; approvals changed by D-029) and are built in P03-M5. Custom roles, the role names of Development Prompt 004 and seven platform roles are also Approved (D-138 to D-140, D-031); the tables below are brought up to date with the code, in P03-M5 for tenant roles and P03-M10 for platform roles.

## Model

- **Permissions** are small, named actions, such as `events.publish`. Code checks permissions, never role names.
- **Roles** are sets of permissions. A member may hold several. Their permissions add up; nothing takes away. What no role grants is refused.
- **Scope** limits a role to the whole workspace, chosen events, or chosen gates.
- **Grants** belong to a membership, so one person can hold different roles in different tenants.

## Permission names

`area.object.action`, in lower case. Code holds a name only once something checks it (P004 §22).

| State | Names |
|---|---|
| First set, P03-M5 and P03-M9 | `tenant.settings.read`, `.update`; `tenant.members.read`, `.invite`, `.suspend`, `.revoke`; `tenant.roles.read`, `.create`, `.update`, `.assign`; `tenant.security.read`, `.update`; `tenant.audit.read` |
| Reserved for later phases | `events.*`, `tickets.*`, `attendees.*`, `payments.*`, `admission.*`, `reports.*`. For staff, `platform.*` as listed in P005 §41: the boundary in P03-M10, the rest in P04 |

## Default tenant roles

| Permission area | Owner | Admin | Event manager | Finance | Marketing | Support | Gate supervisor | Gate agent | Viewer |
|---|---|---|---|---|---|---|---|---|---|
| Workspace settings | Full | Full | – | – | – | – | – | – | – |
| Members and roles | Full | Below own level | – | – | – | – | – | – | – |
| Create and edit events | Full | Full | Assigned | – | – | – | – | – | – |
| Publish events | Yes | Yes | Assigned | – | – | – | – | – | – |
| Design and pages | Full | Full | Assigned | – | Edit | – | – | – | – |
| Orders and tickets | Full | Full | Assigned | View | – | View, resend | – | – | View |
| Attendee personal data | View | View | Assigned | – | – | View | – | Name at scan | – |
| Export personal data | Yes | Grantable | Grantable | – | – | – | – | – | – |
| Request refund | Yes | Yes | Yes | Yes | – | Yes | – | – | – |
| Approve requests, such as refunds | Yes | Yes | – | Refunds | – | – | – | – | – |
| Payment connection, payout details | Yes | – | – | View | – | – | – | – | – |
| Finance and reconciliation | Full | View | – | Full | – | – | – | – | – |
| Gates and agents | Full | Full | Assigned | – | – | – | Assigned | – | – |
| Scan | Yes | Yes | Assigned | – | – | – | Assigned | Assigned | – |
| Override | – | – | – | – | – | – | Assigned | – | – |
| Audit log | View | View | Assigned | View money | – | – | – | – | – |
| Billing | Full | View | – | View | – | – | – | – | – |

Owners and admins do not get override by default. They can assign themselves a supervisor role for an event, which leaves a record.

## Who approves

Approved (D-029); built with the permissions in P03-M5 and used from the first feature that needs an approval.

- Owners and admins approve by default. Finance also approves refunds.
- An owner or admin can give approval to any other member, for all requests or one kind, and take it away again. It is a grant on the membership, so it ends with the membership and leaves an audit record.
- Rules 1 and 2 below still apply: people give only what they hold, and nobody approves their own request.
- The same holds for other responsibilities, such as reviewing: they are assigned to people in the system, never written into code as a name.

## Platform roles

| Role | Purpose |
|---|---|
| Platform administrator | Staff, configuration, tenant status |
| Platform operations | Health, jobs, tenant support without personal data |
| Platform finance | Rates, billing, payment exceptions |
| Platform security | Audit, incidents, access reviews |
| Platform support | Time-limited access to tenant data, with a reason |

Platform roles and tenant roles never mix in one account.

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
