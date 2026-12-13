# Globalization

**Status:** Global readiness is Approved (P001 §11). Design is Proposed.

Kenya is the initial default market. It is configuration, not an assumption in code.

## Market profile

A market record holds defaults and limits for a country: default currency, languages, timezone choices, address format, tax rules, payment providers, available features, and links to legal terms. Opening a market means adding and approving a profile, plus any provider adapter.

## Rules

| Topic | Rule |
|---|---|
| Country | ISO 3166-1 alpha-2 code |
| Currency | ISO 4217 code and its own decimal places. KES has 2, UGX 0, KWD 3 |
| Currency per event | One selling currency per event in the MVP (Proposed, D-222) |
| Conversion | Never silent. Totals in different currencies are not added together |
| Phone | Stored in E.164 form; entered with a country selector; checked by a maintained library |
| Address | Country-specific fields; postcode not assumed |
| Names | One full-name field; no forced first and last name |
| Time | Instants in UTC; event timezone as an IANA name |
| Display | Event times appear in the event's timezone with the zone shown. Virtual events also show the viewer's time |
| Formatting | Dates, numbers and currency use the user's locale through the browser's `Intl` features |
| Language | BCP 47 tags; all text in catalogues; plural rules handled by the library |
| Direction | Logical CSS properties (`inline-start`), so right-to-left can be added without restyling |
| Tax | Rates with effective dates, by market and item type. Never constants in code |

## Event times need care

Store the organizer's local date, time and timezone along with the calculated instant. If a government changes its clock rules before the event, the instant can be recalculated. Kenya has no daylight saving, so bugs here will not show up in local testing. Automated tests must use zones that change, such as `Europe/London` and `America/New_York`.

## Content languages

Interface text is translated by Tick'Events. Event content is written by organizers, may have several language versions later, and is never machine-translated without a label.

## Country launch checklist

Legal entity and tax position; payment providers; data protection registration and transfer rules; consumer and refund law; messaging sender rules; language; support hours. Track items in the [compliance register](../06-security-and-compliance/COMPLIANCE_REGISTER.md).

## Verification

- A search in CI for hardcoded `KES`, `+254` and `Africa/Nairobi` outside configuration, seeds and tests: `npm run check:market`, part of `npm run lint`. Comments may name them. An exception is listed in `scripts/check-market.mjs` with its reason; the only one is the ISO 4217 table in `money.rs`.
- End-to-end tests for a second market with a zero-decimal currency and a timezone that observes daylight saving.
- A pseudo-language with longer text, and a right-to-left layout check.
