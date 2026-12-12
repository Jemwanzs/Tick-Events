# Product vision

**Status:** Approved direction (P001 §5). Measures of success are Proposed.

## What Tick'Events is

Tick'Events is an event operating system. It covers the whole life of an event: planning, branding, publishing, registration, ticketing, payment, accreditation, admission, operations, communication, finance and reporting. Selling tickets is one part of that.

## Who it serves

Individuals, businesses, institutions and professional event agencies. One platform must suit a small private event and a large professional conference, without separate systems or custom development.

## Where it operates

Kenya is the first market. The architecture must allow expansion to other countries without a rewrite. See [GLOBALIZATION](../04-architecture/GLOBALIZATION.md).

## Principles

1. **Self-service.** An organizer goes from sign-up to a published event without a developer.
2. **Simple first, deep when needed.** Quick Event and Advanced Event use the same engine.
3. **Mobile first.** Most attendees and gate staff are expected to be on phones. The pilot should confirm this.
4. **Trust in money.** Every amount can be traced from order to settlement.
5. **Trust at the gate.** One entitlement admits once, unless the organizer's rules say otherwise.
6. **Organizer brand first.** Events carry the organizer's identity; Tick'Events stays recognizable but secondary.
7. **Honest software.** Nothing claims to work that has not been verified.

## Long-term objective

People and organizations in different countries create and manage events independently on one secure, configurable platform.

## Proposed measures of success

No targets are set. Baselines should come from the pilot.

| Measure | Why it matters |
|---|---|
| Time from sign-up to first published event | Tests self-service |
| Share of events published without support contact | Tests self-service |
| Checkout completion rate by payment method | Tests mobile checkout |
| Median and 95th percentile scan-to-result time | Tests the gate |
| Duplicate admissions per online-scanned event | Must be zero |
| Unreconciled payments older than one working day | Tests financial control |

## What it is not

- Not a payment institution. SyncScore Limited is not assumed to be authorized to hold customer funds (P001 §10).
- Not a set of separate apps. The experiences share one platform.
- Not everything at once. Extensions follow the [roadmap](../07-development/DEVELOPMENT_ROADMAP.md).
