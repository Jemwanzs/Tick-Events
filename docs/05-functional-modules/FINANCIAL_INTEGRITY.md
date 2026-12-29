# Financial integrity (M11 and the ledger)

**Status:** Detailed draft; the calculator (P04-M5 part 4a) and the discount register (part 4b) are built. Separation of money types and exact arithmetic are Approved (P001 §13). The ledger design is Proposed. Core in P09, full finance module in P12.

## Rules

1. Amounts are integer minor units with a currency. Binary floating point is not used anywhere in the path, including the frontend.
2. One shared function in the backend calculates totals, fees and tax.
3. Every order stores the rates and amounts used.
4. Ledger entries are never edited or deleted. Corrections are new entries.
5. Every balance can be rebuilt from entries.
6. Different currencies are never added together.

## Ledger

Each business event posts one balanced transaction: debits equal credits in each currency.

| Account type | Meaning |
|---|---|
| Provider clearing | Money the provider has collected and not yet settled |
| Organizer proceeds | The organizer's share of ticket sales |
| Platform revenue | SyncScore's fee |
| Provider fees | Cost of processing |
| Tax | Tax recorded separately, for whoever must account for it |
| Refunds payable | Approved and not yet completed |

The accounts do not mean SyncScore holds the money. Their legal and accounting meaning depends on D-201, and an accountant must confirm the chart before P09.

**Example**, using illustrative rates: one ticket at KES 1,500.00, 4% platform fee paid by the organizer, no tax shown, provider fee not yet known.

| Entry | Debit | Credit |
|---|---:|---:|
| Provider clearing | 1,500.00 | |
| Organizer proceeds | | 1,440.00 |
| Platform revenue | | 60.00 |

The provider's fee is posted when its statement confirms it.

## Fees

- Calculated from a versioned rate: plan, market, currency, percentage in basis points, fixed part, cap, dates.
- Paid by the organizer, the buyer, or shared (D-209).
- Rounding method and level are open (D-219). Whatever is chosen, parts must add up exactly to the total.
- The buyer sees the full amount before paying.

## Calculator

**As built (P04-M5 part 4a, D-323).** `tickevents_core::pricing` is the one shared function of rule 2 for plan terms. Every later module that prices a subscription or a ticket fee calls it; none keeps its own arithmetic.

- Inputs are a plan version's price in one currency (base amount, fee rate in basis points, fixed fee per ticket), the discounts that apply, and a **rounding rule the caller names**: halves up, halves to even, always down or always up. There is no default, because D-219 is open.
- A ticket's fee is the rate applied to the ticket price, rounded once, plus the fixed part.
- Discounts take off a percentage of what is left or a fixed amount in the same currency, from the subscription or from the whole fee on a ticket. The highest priority applies first; another applies only if it and every one before it stack. Ties go by reference, so the order of input never changes the answer.
- A discount larger than what is left is refused, never set to zero. Every quote's lines add up exactly to its total.
- Generated cases in every currency of the ISO table (0, 2 and 3 decimal places) check that each share is within one minor unit of the exact value and that quotes add up and never go below zero.
- Until D-219 is decided, staff use it only for previews: "Work out a quote" on a plan version (`POST /api/v1/staff/plans/{id}/versions/{version}/quote`, for `platform.plans.read`), with up to five what-if discounts. Nothing is charged, sent or kept.

## Discount register

**As built (P04-M5 part 4b, D-324).** Discounts and commercial overrides are records in `commercial_adjustments`, and the calculator is the only thing that applies them.

- Each has a lasting reference, never used again, and its terms: what it takes off (the subscription or the fee on each ticket), a percentage in basis points or a fixed amount in integer minor units with its currency, priority, whether it stacks, who it is for (a plan, a country or one workspace), its dates, a most-uses figure, the reason and who asked.
- **Every discount needs a second person** (`discount.grant` request), because no limit below which one could apply at once has been set. One right asks, another decides.
- Terms never change. The database allows only pending to approved, and approved to ended; ending only brings the end forward. A discount is in force from the later of its start and its approval until its end.
- A fixed amount larger than the plan's published subscription price in that currency is refused when asked, and the calculator still refuses any result below zero.
- Approved discounts in force feed staff quotes. Orders and invoices do not exist yet, so the most-uses figure is recorded and nothing uses one up.
- Nothing charges, renews, or changes an invoice or a settled transaction (P005 §19). A later invoice keeps the discount lines it was issued with.

## Kinds of money (P005 §20)

The calculator and, later, the ledger keep these apart. The first two are the organizer's, collected on their behalf, and **never SyncScore revenue by default**.

| Kind | Whose | Where it comes from |
|---|---|---|
| Organizer ticket sales | Organizer | Orders (P08, P09) |
| Gross merchandise value | Reporting total of ticket sales, not revenue | Orders |
| Payment processing fees | Provider's charge | Provider statements (P09) |
| Organizer revenue | Organizer, after fees and refunds | Ledger: organizer proceeds |
| Tick'Events transaction fees | SyncScore | Calculator: ticket fee |
| Tick'Events subscription revenue | SyncScore | Calculator: subscription, from `tenant_subscriptions` |
| Taxes | Whoever must account for them | Tax rules (open, P12) |
| Refunds, chargebacks | Reverse the entries they correct | Refund and dispute records (P09, P12) |
| Organizer settlements | Organizer, paid by the provider | Settlement records (P09, P12) |

Contracts for later phases, each consuming the approved plans, subscriptions, discounts and this calculator rather than its own copy: invoice generation and subscription billing (P12) price a period with `pricing::subscription`; transaction fee calculation (P09) prices each ticket with `pricing::ticket_fee` and stores the rates and amounts used (rule 3); payment reconciliation, revenue reporting, credit notes, refund accounting, settlement and tax reporting read ledger entries, never recompute them. Billing, ledger posting, collection and settlement stay outside Phase 04.

## Refunds

- Full or partial, for one ticket or a whole order.
- Total refunds, including those in progress, never exceed the amount paid. This is checked under a lock.
- Requester and approver are different people above a threshold.
- The ticket is voided on approval.
- Open rules: who bears the provider fee, whether the platform fee is returned, time limits, refunds after admission, and refunds when an event is cancelled and the organizer has already been paid (D-207).

## Reconciliation

Daily, for each provider account: fetch the statement, match by provider reference, compare amount and currency, and classify.

| Class | Next step |
|---|---|
| Matched | Close |
| Missing locally | Investigate; create an exception |
| Missing at provider | Query, then correct |
| Amount differs | Investigate |
| Settlement differs | Compare fees and adjustments |

A day is reconciled only when every difference is explained. Differences are never written off automatically.

## Settlement tracking

Records what the provider paid, to whom, when, and which payments it covers. Wording on screens must say who is paying.

## Acceptance criteria

- **FIN-A** The sum of all ledger transactions is zero in each currency, checked continuously.
- **FIN-B** Order total equals items plus fees plus tax minus discounts, exactly, for thousands of generated cases.
- **FIN-C** Changing a rate does not change any past order.
- **FIN-D** Simultaneous refund requests cannot exceed the paid amount.
- **FIN-E** The application role cannot update or delete a ledger entry, proven by a database test.
- **FIN-F** Currencies with 0, 2 and 3 decimals calculate and display correctly.
- **FIN-G** Report totals equal ledger totals.
