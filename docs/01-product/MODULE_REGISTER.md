# Module register

**Status:** Module list Approved (P001 §9). Release column Proposed (D-204). Every module is **Planned**: nothing has been built.

## Organizer workspace

| ID | Module | Responsibility | Phase | Release |
|---|---|---|---|---|
| M01 | Dashboard | Business and event analytics | P05 shell, P12 full | Basic in MVP |
| M02 | Event Book | Event registry and Event 360 | P06 | MVP |
| M03 | Event Studio | Event creation and configuration | P06 | MVP |
| M04 | Design Studio | Banners, tickets, badges, branding | P07 | Basic in MVP |
| M05 | Ticket Book | Ticket issuance and management | P08 | MVP |
| M06 | Attendee Book | Attendee records and profiles | P08 | MVP |
| M07 | Orders | Purchases and reservations | P08 | MVP |
| M08 | Access Control | Admission rules, gates, scanners | P10 | MVP |
| M09 | Event Operations | Sessions, teams, schedules | P11 | After MVP; gate teams arrive in P10 |
| M10 | Payments | Collections and verification | P09 | MVP |
| M11 | Finance | Reconciliation, settlements, expenses | P09 core, P12 full | Reconciliation in MVP |
| M12 | Marketing | Campaigns, promotions, referrals | P11 | After MVP |
| M13 | Communications | Email, SMS, WhatsApp | P11; transactional email earlier (D-116) | Transactional email in MVP |
| M14 | Partners & Sponsors | Sponsors, exhibitors, vendors | P11 | After MVP |
| M15 | Reports & Analytics | Operational and financial reporting | P12 | Exports in MVP |
| M16 | Integrations | External services | P09 onwards | Payment connection in MVP |
| M17 | Users & Access | Roles, permissions, security | P03, P05 | MVP |
| M18 | Settings | Tenant configuration | P05 | MVP |
| M19 | Subscription & Billing | Platform fees, subscriptions | P12 | Fee recording in MVP |
| M20 | Help Centre | Self-service support | P11 to P13 | Basic articles in MVP |

Specification: [ORGANIZER_WORKSPACE](../05-functional-modules/ORGANIZER_WORKSPACE.md).

## Other experiences

| ID | Experience | Phase | Release | Specification |
|---|---|---|---|---|
| X01 | Public marketplace and event pages | P07 | MVP | [PUBLIC_MARKETPLACE](../05-functional-modules/PUBLIC_MARKETPLACE.md) |
| X02 | Attendee portal | P08 | MVP | [ATTENDEE_PORTAL](../05-functional-modules/ATTENDEE_PORTAL.md) |
| X03 | Event scanner | P10 | MVP | [ACCESS_CONTROL](../05-functional-modules/ACCESS_CONTROL.md) |
| X04 | Partner portal | P11 | After MVP | Not specified yet; see M14 |
| X05 | Platform owner console | P04, extended later | MVP | [PLATFORM_OWNER_CONSOLE](../05-functional-modules/PLATFORM_OWNER_CONSOLE.md) |

## Shared engines

Several modules depend on these, so each has its own specification.

| Engine | Used by | Specification |
|---|---|---|
| Ticketing engine | M03, M05, M06, M07, X01, X02 | [TICKETING_ENGINE](../05-functional-modules/TICKETING_ENGINE.md) |
| Payment integrations | M07, M10, M16, X01, X02 | [PAYMENT_INTEGRATIONS](../05-functional-modules/PAYMENT_INTEGRATIONS.md) |
| Financial ledger | M10, M11, M15, M19, X05 | [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md) |
