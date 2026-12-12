# Financial integrity (M11 and the ledger)

**Status:** Detailed draft. Separation of money types and exact arithmetic are Approved (P001 §13). The ledger design is Proposed. Core in P09, full finance module in P12.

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
