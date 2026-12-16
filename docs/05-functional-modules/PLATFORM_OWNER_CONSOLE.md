# Platform owner console (X05)

**Status:** Outline. A separate console for authorized SyncScore administrators is Approved (P001 §10). Details Proposed. Foundation in P04; extended in P09, P12 and P13.

## Purpose

Lets SyncScore run the platform: tenants, plans, configuration, security, operational reporting and payment exceptions. It is not a way to browse customers' data.

## Functions

| Area | P04 foundation | Later |
|---|---|---|
| Tenants | List, view status, suspend, restore | Verification review |
| Staff | Roles, multi-factor enforcement, sessions | |
| Configuration | Market profiles, feature switches | Rates and plans (P09, P12) |
| Audit | Search platform actions | Alerts |
| Payments | | Exception queue, provider health (P09) |
| Billing | | Subscriptions, invoices (P12) |
| Operations | System health summary | Job failures, message delivery |
| Reports | Tenant and event counts | Platform revenue from the ledger |

## Navigation (Proposed, P003 §14)

| Group | Items |
|---|---|
| Platform Overview | Global Dashboard, Platform Analytics |
| Business Management | Organizers & Tenants, Events Overview, Subscription Management, Billing & Revenue |
| Operations | Payment Exceptions, Support Centre, System Activity |
| Security & Governance | Security Centre, Audit Logs, Compliance, Platform Configuration |
| Platform Management | Feature Flags, Brand & Templates, Integrations, Country & Market Settings, Platform Administrators |

These are navigation proposals, not built functions. The shell (P02-M7, regrouped in P02-M10) is dark with the platform logo, so it is never mistaken for a customer's workspace. Items have stable `X05.*` ids. Access will be enforced by the backend; there is no temporary bypass, and the preview has no data.

## Access rules (Proposed)

1. Platform staff accounts are separate from organizer accounts, and multi-factor authentication is mandatory.
2. Attendee personal data is hidden by default.
3. Viewing it needs a reason and a support reference. Access is time-limited and audited.
4. Staff cannot sign in as a customer. Any future support view must be read-only, time-limited and visible to the tenant (D-217).
5. Suspending a tenant, changing rates and resolving money exceptions need a second approver.
6. Nobody approves their own request.

## Suspending a tenant

Suspension can harm ticket holders of events already sold. The effect on existing tickets, scanning, refunds and payouts must be decided before P04 is completed (D-227). Proposed default: stop new sales and publishing, keep passes and admission working, and review payouts with the provider.

## First administrator

Created by a one-time command run by an authorized operator, never by a default password or an open sign-up page.

## Acceptance criteria

- A tenant owner receives 404 from every console endpoint.
- A platform staff member without multi-factor authentication cannot open the console.
- Opening attendee data without a reason is refused by the backend.
- Each action in the access rules has an audit record naming the actor, target, reason and time.
