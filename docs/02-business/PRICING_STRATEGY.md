# Pricing strategy

**Status:** Illustrative planning assumptions (P001 §13). Not approved production pricing (D-202).

## Illustrative plans, Kenya

| Plan | Monthly | Platform ticket fee |
|---|---:|---:|
| Starter | Free | 4% |
| Growth | KES 2,500 | 2.5% |
| Professional | KES 7,500 | 1.5% |
| Enterprise | Negotiated | Negotiated |

Payment processing fees and taxes are separate.

## Illustrative plans, international

From P005 §15. No ticket fee was given for these.

| Plan | Monthly |
|---|---:|
| Starter | USD 0 |
| Growth | USD 29 |
| Professional | USD 79 |
| Enterprise | Custom |

Both tables serve as test data in P04-M5. They are never published to customers without approval (D-202).

## When each plan pays for itself

Derived from the figures above, before tax:

| Moving from | Extra monthly cost | Fee saving | Break-even monthly ticket sales |
|---|---:|---:|---:|
| Starter to Growth | KES 2,500 | 1.5 points | KES 166,667 |
| Growth to Professional | KES 5,000 | 1 point | KES 500,000 |
| Starter to Professional | KES 7,500 | 2.5 points | KES 300,000 |

An organizer with irregular events could subscribe for one month around a large event and then cancel. Pricing needs an answer for that, such as annual terms or per-event plans.

## Rules the system must support

- Rates by plan, country and currency, with effective dates.
- A fee charged to the organizer, to the buyer, or split between them.
- Percentage, fixed and combined fees, with minimums and caps.
- Discounts, trials and negotiated rates.
- The rate used is stored on the order and never recalculated later.

## Questions to settle

1. Who pays the fee by default, organizer or buyer? (D-209)
2. Is the platform fee returned when a ticket is refunded? (D-207)
3. Is rounding applied per ticket or per order, and in whose favour? (D-219)
4. Are free tickets really free on every plan, and is there a fair-use limit?
5. Are prices shown with or without VAT?
6. What do competitors charge? No comparison has been done (GAP-009).
