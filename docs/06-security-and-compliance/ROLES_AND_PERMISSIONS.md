# Roles and permissions

**Status:** Role-based access with fine-grained permissions is Approved (P001 §12). The default tenant roles and their matrix are Approved (D-231, D-028) and are built in P03-M5. Platform roles are settled in P04.

## Model

- **Permissions** are small, named actions, such as `events.publish`. Code checks permissions, never role names.
- **Roles** are sets of permissions. Default roles come first; custom roles may follow.
- **Scope** limits a role to the whole workspace, chosen events, or chosen gates.
- **Grants** belong to a membership, so one person can hold different roles in different tenants.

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
| Approve refund | Yes | Grantable | – | Yes | – | – | – | – | – |
| Payment connection, payout details | Yes | – | – | View | – | – | – | – | – |
| Finance and reconciliation | Full | View | – | Full | – | – | – | – | – |
| Gates and agents | Full | Full | Assigned | – | – | – | Assigned | – | – |
| Scan | Yes | Yes | Assigned | – | – | – | Assigned | Assigned | – |
| Override | – | – | – | – | – | – | Assigned | – | – |
| Audit log | View | View | Assigned | View money | – | – | – | – | – |
| Billing | Full | View | – | View | – | – | – | – | – |

Owners and admins do not get override by default. They can assign themselves a supervisor role for an event, which leaves a record.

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

Refunds above a threshold; payout detail changes; rate and fee changes; manual payment resolution; tenant suspension; bulk voiding; export of large attendee lists. Thresholds and what one-person workspaces do are open (D-207, D-231). A single owner cannot supply a second approver, so they may need a delay plus multi-factor confirmation instead.
