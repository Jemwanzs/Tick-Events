# Brand asset register

**Status:** Current on 2026-12-13. Files live in [assets/brand](../../assets/brand/README.md).

## Held

| Asset | File | Standing | Notes |
|---|---|---|---|
| Brand board 01, platform overview | [PNG](../../assets/brand/reference/brand-board-01-platform-overview.png) | Reference only | Cream and brown direction, ticket logo, sample screens. Uses an older palette and Poppins |
| Brand board 02, identity exploration | [PNG](../../assets/brand/reference/brand-board-02-identity-exploration.png) | Reference only | Three logo concepts, name variants, tagline options. Its checklist says name and trademark availability are unverified |

| Brand board 03, Prompt 002 | [PNG](../../assets/brand/reference/brand-board-03-prompt-002.png) | Reference only | The clearest view of the ticket logo: light, dark, wordmark, app icon and icon sizes |
| "TE" monogram | [PNG](../../assets/brand/reference/alternative-te-monogram.png) | Alternative, undecided (D-233) | Orange and pink. Its edges carry stray coloured pixels |
| "TE" monogram with wordmark | [PNG](../../assets/brand/reference/alternative-te-lockup-dark.png) | Alternative, undecided (D-233) | White text, so it works only on dark backgrounds |

None is production artwork, and the boards contain illustrative data.

## In use, provisional

Drawn for development from board 03, in the approved palette. **Not approved artwork** (TD-001).

| Asset | Master | Used for |
|---|---|---|
| Symbol, one colour, transparent | [SVG](../../assets/brand/provisional/tickevents-symbol.svg) | The logo on light and dark backgrounds |
| Browser icon | [SVG](../../assets/brand/provisional/tickevents-favicon.svg) | Browser tab |
| App icon, square | [SVG](../../assets/brand/provisional/tickevents-app-icon.svg) | Source of the 180, 192 and 512 px icons |

The wordmark is live text in Outfit with a highlighted apostrophe. The web app imports the symbol and browser icon straight from this folder, so there is no second copy. `npm run brand:icons` draws the PNG icons into `apps/web/public/icons/`; commit the result.

**Font:** Outfit, SIL Open Font License 1.1, from the `@fontsource-variable/outfit` package. It is served from our own site.

## Missing

| Asset | Needed for | Needed by | Gap |
|---|---|---|---|
| Approved logo, SVG: full with slogan, symbol, wordmark | All interfaces | P02 | GAP-001 |
| Reversed and single-colour versions | Dark mode, printing | P02 | GAP-001 |
| App icons, including maskable | PWA, browser tab | P02 | GAP-001 |
| Social sharing image | Public pages | P07 | GAP-001 |
| Default pass artwork | Passes | P08 | GAP-001 |
| SyncScore Limited logo | Endorsement | P07 | GAP-002 |
| Licensed default event images | Templates | P07 | GAP-003 |

Photographs inside the mockups have no recorded licence. One (IMG-13) shows a third-party web address. Do not reuse them.

## Adding an asset

Record the source, owner, licence, approval and date here. Use the name pattern `tickevents-<asset>-<variant>.<ext>`.
