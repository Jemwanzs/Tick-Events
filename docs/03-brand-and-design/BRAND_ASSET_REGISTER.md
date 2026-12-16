# Brand asset register

**Status:** Current on 2026-12-14. Files live in [assets/brand](../../assets/brand/README.md).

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
| "TE" symbol, any surface | [PNG](../../assets/brand/logo/tickevents-symbol.png) | 1254 × 1254 | Browser icons; app icons on a Midnight square |

## Generated set

`npm run brand:images` ([script](../../scripts/brand-images.mjs)) crops and scales these masters, keeping their proportions, and places them on a transparent or Midnight Black (#101014) ground. It never redraws, traces or recolours them, and no raster file is renamed to SVG. Commit the result. Never edit the generated files by hand.

| File | Size | From | Used for |
|---|---|---|---|
| `apps/web/src/assets/logo-on-dark.webp` | 504 × 144 | Logo | Page header (`Logo` component) |
| `apps/web/public/icons/favicon-16.png`, `-32`, `-48` | 16, 32, 48 | Symbol, transparent | Browser tabs |
| `apps/web/public/favicon.ico` | 16, 32 and 48 in one file | The three favicons | Browsers and tools that ask for `/favicon.ico` |
| `apps/web/public/icons/favicon-192.png` | 192 | Symbol, transparent | High-density browser icon |
| `apps/web/public/icons/app-icon-180.png` | 180 | Symbol on Midnight, 80% | Apple home screen |
| `apps/web/public/icons/app-icon-192.png`, `-512` | 192, 512 | Symbol on Midnight, 80% | Web app manifest |
| `apps/web/public/icons/app-icon-maskable-512.png` | 512 | Symbol on Midnight, 56% | Manifest maskable icon; stays inside Android's circular crop |
| `apps/web/public/social/tickevents-social-1200x630.png` | 1200 × 630 | Logo on Midnight, 80% | Link previews. Not yet referenced by any page: a preview needs an absolute address, which comes with the domain (P07) |

The browser test `logo, icons and manifest are served` checks that every icon the page and manifest name is served as an image, and that the manifest has a maskable icon.

**Font:** Outfit, SIL Open Font License 1.1, from the `@fontsource-variable/outfit` package. It is served from our own site.

## Missing

| Asset | Needed for | Needed by | Gap |
|---|---|---|---|
| Logo and symbol as vector files (SVG) | Print, large sizes, sharper small icons; a light-surface version needs one | P02, still missing | GAP-001 |
| Logo for light surfaces | Documents, emails, light pages | P02 | GAP-001 |
| Single-colour version | Stamps, receipts, small print | P08 | GAP-001 |
| Default pass artwork | Passes | P08 | GAP-001 |
| SyncScore Limited logo | Endorsement | P07 | GAP-002 |
| Licensed default event images | Templates | P07 | GAP-003 |

Photographs inside the mockups have no recorded licence. One (IMG-13) shows a third-party web address. Do not reuse them.

## Adding an asset

Record the source, owner, licence, approval and date here. Use the name pattern `tickevents-<asset>-<variant>.<ext>`.
