# Brand asset register

**Status:** Current on 2026-12-13. Files live in [assets/brand](../../assets/brand/README.md).

## Held

| Asset | File | Standing | Notes |
|---|---|---|---|
| Brand board 01, platform overview | [PNG](../../assets/brand/reference/brand-board-01-platform-overview.png) | Reference only | Cream and brown direction, ticket logo, sample screens. Uses an older palette and Poppins |
| Brand board 02, identity exploration | [PNG](../../assets/brand/reference/brand-board-02-identity-exploration.png) | Reference only | Three logo concepts, name variants, tagline options. Its checklist says name and trademark availability are unverified |

| Brand board 03, Prompt 002 | [PNG](../../assets/brand/reference/brand-board-03-prompt-002.png) | Reference only | Shows the earlier ticket logo, replaced by D-017 |

None is production artwork, and the boards contain illustrative data.

## Approved logo

Supplied and approved by the owner on 2026-12-13 (D-017). Rights belong to SyncScore Limited, as supplied; confirm the artwork's origin in the trademark check (D-208).

| Asset | Master | Size | Used for |
|---|---|---|---|
| Logo with wordmark and slogan, for dark surfaces | [PNG](../../assets/brand/logo/tickevents-logo-on-dark.png) | 2172 × 724 | Page header |
| "TE" symbol, any surface | [PNG](../../assets/brand/logo/tickevents-symbol.png) | 1254 × 1254 | Browser icon; app icons on an espresso square |

`npm run brand:images` crops and scales these masters for the web, without redrawing them. Commit the result. Never edit the generated files in `apps/web/src/assets/` and `apps/web/public/icons/`.

**Font:** Outfit, SIL Open Font License 1.1, from the `@fontsource-variable/outfit` package. It is served from our own site.

## Missing

| Asset | Needed for | Needed by | Gap |
|---|---|---|---|
| Logo and symbol as vector files (SVG) | Print, large sizes, sharper icons | P02 | GAP-001 |
| Logo for light surfaces | Documents, emails, light pages | P02 | GAP-001 |
| Single-colour version | Stamps, receipts, small print | P08 | GAP-001 |
| Social sharing image | Public pages | P07 | GAP-001 |
| Default pass artwork | Passes | P08 | GAP-001 |
| SyncScore Limited logo | Endorsement | P07 | GAP-002 |
| Licensed default event images | Templates | P07 | GAP-003 |

Photographs inside the mockups have no recorded licence. One (IMG-13) shows a third-party web address. Do not reuse them.

## Adding an asset

Record the source, owner, licence, approval and date here. Use the name pattern `tickevents-<asset>-<variant>.<ext>`.
