# Globalization

**Status:** Global readiness is Approved (P001 §11). Design is Proposed.

Kenya is the initial default market. It is configuration, not an assumption in code.

## Market profile

A market record holds defaults and limits for a country: default currency, languages, timezone choices, address format, tax rules, payment providers, available features, and links to legal terms. Opening a market means adding and approving a profile, plus any provider adapter. A market is planned, in internal testing, in pilot, active, restricted or suspended, and none is active by default (P005 §21, built in P04-M4).

### As built (P04-M4 part 1, D-294)

The console keeps three registers, under Global configuration: countries and markets, currencies and languages (migration 0021). They are registers, not defaults: nothing is seeded, Kenya included, and a new market starts as planned with every switch off.

| Part | What is kept |
|---|---|
| Currency | An ISO 4217 code from the list in `core/src/money.rs`, with its own decimal places; enabled or disabled. One that a market offers cannot be disabled |
| Language | A BCP 47 tag, its writing direction and the state of its translation (planned, translating, reviewed); enabled or disabled. Listing a language translates nothing: the interface offers only the catalogues it ships, English today |
| Market | One per ISO 3166-1 country (the list in `core/src/country.rs`, shared with profiles): currencies and a default, languages and a default, IANA time zones and a default, a telephone country code, a note, a state and three switches (organizer registration, event publishing, paid events, which needs publishing) |
| Checklist | Seven prerequisites per market (legal entity and tax, payment providers, data protection, consumer law, messaging, language, support), each met or not with a note. It informs opening; it does not block it |

Moving to pilot, restricted or active, or switching something on while the market is open, is a `market.open` request that needs `platform.markets.activate` and a second person (ADR 0008). Closing applies at once. Time zones are checked by the database function `is_time_zone`, which profiles use too. No exchange rates are kept. **Markets limit nothing yet:** onboarding (P05) and events (P06) will read them, and the console says so.

Address formats, tax rules, payment providers and legal links are not in the market record yet; they come with the phases that use them.

## Rules

| Topic | Rule |
|---|---|
| Country | ISO 3166-1 alpha-2 code |
| Currency | ISO 4217 code and its own decimal places. KES has 2, UGX 0, KWD 3 |
| Currency per event | One selling currency per event in the MVP (Proposed, D-222) |
| Conversion | Never silent. Totals in different currencies are not added together |
| Phone | Stored in E.164 form; entered with a country selector; checked by a maintained library |
| Address | Country-specific fields; postcode not assumed |
| Names | First name required; last name and display name optional, so one name is enough (D-137; built in P03-M6) |
| Time | Instants in UTC; event timezone as an IANA name |
| Display | Event times appear in the event's timezone with the zone shown. Virtual events also show the viewer's time |
| Formatting | Dates, numbers and currency use the user's locale through the browser's `Intl` features |
| Language | BCP 47 tags; all text in catalogues in ICU message format; plural rules handled by the library (React Intl) |
| Direction | Logical CSS properties (`inline-start`), so right-to-left can be added without restyling |
| Tax | Rates with effective dates, by market and item type. Never constants in code |

## Event times need care

Store the organizer's local date, time and timezone along with the calculated instant. If a government changes its clock rules before the event, the instant can be recalculated. Kenya has no daylight saving, so bugs here will not show up in local testing. Automated tests must use zones that change, such as `Europe/London` and `America/New_York`.

## Interface text

Built in P02-M8. Code is in `apps/web/src/shared/i18n/`.

- `en.json` holds the text of every page in a normal build. `en.developer.json` holds the text of the developer pages (connection details, gallery, layout previews); only those pages import it, so a normal build carries none of it. `en.account.json` holds the text of the account pages in the same way (P03-M7, `ta()`), so it loads with them. `npm run check:developer-text` proves after a build that neither is in it.
- Components call `t('id', values)`; developer pages call `td()`. Message ids are checked by TypeScript. Lint refuses literal text in components and in props that people read or hear, such as `aria-label`.
- Text, numbers and dates follow one locale: the first of the person's browser languages that has a catalogue, keeping its region (en-GB, en-IN). With none, English. A sentence never mixes one language's words with another's number format. The locale is chosen at start; a language switcher would re-render.
- The page's `lang` attribute is set to that locale.
- A missing message or value throws in developer builds and tests, and is logged in normal builds.
- Developer builds have a pseudo-language, `?locale=en-XA`: every message is at least 40% longer, accented and in brackets. Browser tests check that layouts fit with it at 320, 768 and 1280 px, and that headings, buttons and labels all come from the catalogue.
- Known limits for a second language: field labels are lowercased inside error sentences (GAP-027), and the page description and app manifest are fixed English files (GAP-028).

## Content languages

Interface text is translated by Tick'Events. Event content is written by organizers, may have several language versions later, and is never machine-translated without a label.

## Country launch checklist

Legal entity and tax position; payment providers; data protection registration and transfer rules; consumer and refund law; messaging sender rules; language; support hours. Track items in the [compliance register](../06-security-and-compliance/COMPLIANCE_REGISTER.md).

## Verification

- A search in CI for hardcoded `KES`, `+254` and `Africa/Nairobi` outside configuration, seeds and tests: `npm run check:market`, part of `npm run lint`. Comments may name them. An exception is listed in `scripts/check-market.mjs` with its reason; the only one is the ISO 4217 table in `money.rs`.
- End-to-end tests for a second market with a zero-decimal currency and a timezone that observes daylight saving.
- A pseudo-language with longer text: done in P02-M8 (`tests/e2e/tests/pseudo.spec.ts`).
- A right-to-left layout check: not done. Layouts use logical properties, but nothing has been seen right to left.
