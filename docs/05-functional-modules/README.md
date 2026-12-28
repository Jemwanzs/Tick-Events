# Module documentation guide

**Status:** Current. All specifications are at outline level. Each is completed from the [template](MODULE_SPECIFICATION_TEMPLATE.md) and approved before its phase starts.

| Specification | Covers | Depth now | Complete before |
|---|---|---|---|
| [ORGANIZER_WORKSPACE](ORGANIZER_WORKSPACE.md) | M01 to M20, navigation | Outline for each module | Each module's phase |
| [PLATFORM_OWNER_CONSOLE](PLATFORM_OWNER_CONSOLE.md) | X05 | Outline | P04 |
| [PUBLIC_MARKETPLACE](PUBLIC_MARKETPLACE.md) | X01, event pages, registration QR | Outline | P07 |
| [ATTENDEE_PORTAL](ATTENDEE_PORTAL.md) | X02, passes as attendees see them | Outline | P08 |
| [TICKETING_ENGINE](TICKETING_ENGINE.md) | Categories, stock, orders, tickets, passes, admission credentials | Detailed draft | P08 |
| [PAYMENT_INTEGRATIONS](PAYMENT_INTEGRATIONS.md) | Payment lifecycle, providers | Detailed draft | P09 |
| [FINANCIAL_INTEGRITY](FINANCIAL_INTEGRITY.md) | Ledger, fees, refunds, reconciliation | Detailed draft | P09 |
| [ACCESS_CONTROL](ACCESS_CONTROL.md) | M08, X03 scanner, gates, overrides | Detailed draft | P10 |
| [EVENT_OPERATIONS](EVENT_OPERATIONS.md) | M09, M14, the personal workspace for event staff | Outline from P012 | P11 |

The partner portal (X04) has no specification yet. Its requirements are too thin to write one honestly; see M14 in [ORGANIZER_WORKSPACE](ORGANIZER_WORKSPACE.md#m14-partners--sponsors).

## Creating a module specification

1. Copy the template to `docs/05-functional-modules/<MODULE>.md`.
2. Fill in each section. Write "Not applicable" with a reason, or link to an open decision. Do not guess a business rule.
3. Link requirement IDs, and add tests to [REQUIREMENTS_TRACEABILITY](../10-project-governance/REQUIREMENTS_TRACEABILITY.md).
4. Get approval before implementation.
