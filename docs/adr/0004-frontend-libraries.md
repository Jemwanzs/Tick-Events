# 0004. Frontend libraries for the design system

- **Status:** Accepted
- **Date:** 2026-12-13
- **Decision ID:** D-110, D-021
- **Approved by:** Product owner, owner message 2026-12-13 (D-021)
- **Requirements:** P02-A3, P02-A5, P02-A7

## Context

Phase 02 needs accessible building blocks, translation, forms and a styling method. The first page already loads about 109 KB of compressed JavaScript against a proposed budget of 150 KB, so the size of each library decides how it can be used.

**Measurement.** Each candidate did the same job in a small Vite 8 test app outside the repository, built for production and compressed with gzip at level 9. Figures are what the candidate adds to React 19 alone (65.7 KB).

| Need | Candidate | Added |
|---|---|---|
| Building blocks: dialog, menu, select and a validated field | React Aria Components 1.23.0 | 60.3 KB |
| | Base UI 1.9.0 | 57.0 KB |
| | Radix UI 1.8.4 (no field; it has none) | 34.6 KB |
| Dialog alone | React Aria Components | 25.5 KB |
| | Base UI | 19.4 KB |
| | Radix UI | 9.6 KB |
| Translation: one plural message | Lingui 6.13 (messages compiled in advance) | 2.7 KB |
| | React Intl 12.2.3 | 13.8 KB |
| | i18next 27.2 with react-i18next | 17.8 KB |
| Form with two validated fields | React Hook Form 7.93 + Valibot 1.6 | 14.1 KB |
| | TanStack Form 1.33 + Valibot | 15.7 KB |
| | React Hook Form + Zod 4.6 (`zod/mini`: 17.7 KB) | 34.8 KB |

Shared code means the figures do not add exactly. Tailwind CSS produces a stylesheet and no JavaScript. All licences are on the accepted list: MIT, Apache-2.0 and BSD-3-Clause.

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| React Aria Components | Strongest screen reader and touch behaviour; number, currency and date fields that follow the locale and time zone | Largest |
| Radix UI | Smallest | No form, number or date fields; we would build the hardest parts ourselves |
| Base UI | Middle size, fields included | Younger; no locale-aware number or date fields |
| Lingui | Smallest translation runtime | Needs a compile step that may not yet work with Vite 8 |
| React Intl | Standard message format with plurals; no build step | 14 KB on every page |

## Decision

- **Styling:** Tailwind CSS 4, with its theme built only from our tokens (D-110).
- **Building blocks:** React Aria Components.
- **Translation:** React Intl.
- **Forms:** React Hook Form with Valibot.

Building blocks and forms load only on the screens that use them. Translation loads on every page.

## Consequences

- Each library is installed in the milestone that first uses it: Tailwind and React Aria Components in P02-M1, React Hook Form and Valibot in P02-M4, React Intl in P02-M8. Nothing unused is shipped.
- Every page grows by about 14 KB for translation, to roughly 123 KB.
- A screen that opens a dialog pays for it the first time it does so. Each such chunk is measured.
- Tailwind's reset and default colours are left out, so the existing styles and the token rule still hold.
- Found in P02-M1: React Aria adds two small fixed stylesheets, which our content security policy blocked. D-121 proposes allowing exactly those two by hash.

## Security, tenancy and money

None directly. The libraries run in the browser and decide nothing about access or money. Form validation helps the user; the backend validates again. Money fields format integer minor units for display and never compute with floating point.

## How it will be checked

- First-page JavaScript is measured in each milestone report against the 150 KB budget.
- Browser tests run under the production content security policy, so a library that needs inline styles or scripts fails there.
- A lint check refuses raw colours outside the token file.

## Revisit when

- First-page JavaScript exceeds 150 KB.
- Lingui's compile step works with our Vite version and the 11 KB saving matters.
- React Aria Components stops supporting our React version.
