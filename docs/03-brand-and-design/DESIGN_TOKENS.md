# Design tokens

**Status:** Colours revised in P02-M9 (P003 §5, D-024). The brand colours and the derived interface values below are Implemented in [tokens.css](../../apps/web/src/styles/tokens.css) and Verified by the contrast test and the browser accessibility checks. The owner approved them on 2026-12-15 (D-125, D-025). The earlier brown and cream palette (D-108, D-109) is superseded by D-024. The type, spacing, radius, elevation and motion values are working values from the approved Phase 02 plan; they can still be tuned.

## Brand palette

From the approved TE logo (D-017); the values are those P003 §5 lists, and they match colours sampled from the logo master (pinks near #F00060, oranges near #F08000).

| Token | Name | Hex | Role |
|---|---|---|---|
| `--brand-pink` | Signature Pink | #FF005C | Dark-mode actions; brand moments |
| `--brand-magenta` | Deep Magenta | #B60070 | Light-mode actions, links and focus |
| `--brand-orange` | Vibrant Orange | #FF6900 | Gradient and illustration only |
| `--brand-amber` | Golden Amber | #FFB800 | Gradient; dark-mode focus ring |
| `--brand-midnight` | Midnight Black | #101014 | Dark background, header, app icon tile |
| `--brand-ivory` | Warm Ivory | #FFFAF3 | Light background; text in dark mode |
| | Pure White | #FFFFFF | Light-mode surfaces |
| `--gradient-brand` | Magenta, pink, orange, amber | | The band under the site header; later the public hero and loading marks |

Components never use `--brand-*` directly. They use the semantic tokens, which name a job and are contrast-tested. The gradient is decoration only: never behind text, and never on cards, tables, buttons or sidebars.

## Measured contrast

Calculated with the WCAG relative luminance formula on 2026-12-14. Text needs 4.5:1, or 3:1 when large. Essential interface graphics need 3:1.

| Brand colour | On Warm Ivory | On white | On Midnight |
|---|---:|---:|---:|
| Signature Pink | 3.74 | 3.88 | 4.89 |
| Deep Magenta | 6.27 | 6.52 | 2.91 |
| Vibrant Orange | 2.78 | 2.89 | 6.57 |
| Golden Amber | 1.67 | 1.73 | 10.95 |
| Midnight | 18.28 | 18.98 | n/a |

**Rules that follow**

1. In light mode, Deep Magenta carries links, filled buttons (white text, 6.52:1) and the focus ring.
2. Signature Pink fails as text on light surfaces (3.74:1). In dark mode it fills buttons with Midnight text (4.89:1), but it is too dark for text on raised dark surfaces, so dark links use the lighter derived pink #FF5C93.
3. Vibrant Orange and Golden Amber are never text or icons on light surfaces. In dark mode amber is the focus ring, so the ring stays visible next to pink buttons.
4. Deep Magenta is not visible enough on Midnight (2.91:1). Do not use it in dark mode for text, icons or focus.
5. Error red (#B42318) is an orange-red, not a brand colour. It is about as dark as Deep Magenta, so error states always carry an icon and words as well as colour.

## Semantic tokens (approved, D-125)

Components use these names, never the brand values.

| Token | Light | Dark |
|---|---|---|
| `color.bg` | #FFFAF3 | #101014 |
| `color.surface` | #FFFFFF | #1A1A21 |
| `color.surface.raised` | #FFFFFF | #25252E |
| `color.text` | #101014 | #FFFAF3 |
| `color.text.muted` | #5C5664 | #C8C2CE |
| `color.link` | #B60070 | #FF5C93 |
| `color.border` (decorative) | #EADFD4 | #3A3A46 |
| `color.border.input` | #8A8292 | #807A8C |
| `color.action.bg` / `.text` | #B60070 / #FFFFFF | #FF005C / #101014 |
| `color.action.hover` | #95005C | #FF4D86 |
| `color.focus` | #B60070 | #FFB800 |
| `color.danger.bg` / `.text` | #B42318 / #FFFFFF | #FF8A7A / #101014 |
| `color.danger.hover` | #931C13 | #FFA89C |
| `color.header` / `.focus` | #101014 / #FFFAF3 | The same |
| `color.success` | #1E6B3A | #6FD08F |
| `color.warning` | #8A5300 | #F0C255 |
| `color.error` | #B42318 | #FF8A7A |
| `color.info` | #1F5F99 | #8EC5FF |
| `color.admit.bg` / `.text` | #1E6B3A / #FFFFFF | #6FD08F / #101014 |
| `color.deny.bg` / `.text` | #B42318 / #FFFFFF | #FF8A7A / #101014 |
| `color.chart` | #B60070 | #FF5C93 |

Lowest measured ratios on the three surfaces of each theme:

| Pair | Light | Dark | Needed |
|---|---:|---:|---:|
| Body text | 18.28 | 14.62 | 4.5 |
| Muted text | 6.81 | 8.72 | 4.5 |
| Links | 6.27 | 5.21 | 4.5 |
| Status colours (success, warning, error, info) | 6.09 | 6.63 | 4.5 |
| Button text on action, and on its hover | 6.52 | 4.89 | 4.5 |
| Button text on danger, and on its hover | 6.57 | 8.29 | 4.5 |
| Header text on header | 18.28 | 18.28 | 4.5 |
| Scan result text on admit, and on deny | 6.52 | 8.29 | 4.5 |
| Input borders | 3.55 | 3.67 | 3 |
| Focus ring | 6.27 | 8.76 | 3 |
| Filled button against the page | 6.27 | 3.91 | 3 |
| Chart bars | 6.27 | 5.21 | 3 |

Links also need an underline or another cue besides colour. The danger pair repeats the error and action-text values under its own name, so the contrast test checks destructive buttons directly. Hover colours are tokens too: fading a button with opacity let the page show through and dropped dark-mode contrast to 4.49:1 (found by WebKit in CI, P02-M7). Scan results have their own tokens (`admit` and `deny`, P02-M10), never brand colours: they reuse the success and error values under names for the job, so the contrast test checks the filled panels directly. `color.chart` (P02-M11) is for a chart with one series; it repeats the link colour. Several series need a palette checked for colour blindness first.

## Typography

| Token | Size / line height | Weight |
|---|---|---|
| `type.display` | clamp(2rem, 5vw, 3rem) / 1.1 | 700 |
| `type.h1` | clamp(1.5rem, 3.5vw, 2rem) / 1.2 | 600 |
| `type.h2` | 1.25rem / 1.3 | 600 |
| `type.h3` | 1.125rem / 1.4 | 600 |
| `type.body` | 1rem / 1.5 | 400 |
| `type.small` | 0.875rem / 1.45 | 400 |
| `type.numeric` | Inherits size, tabular figures; the `numeric` class | 500 |

A system font scaled to Outfit's measurements stands in while Outfit loads, so text does not jump. Form inputs use at least 1rem, so that iOS does not zoom on focus. The font is served from our own site. Outfit's character coverage must be checked before adding languages (GAP-012).

## Other scales

- **Spacing:** 4, 8, 12, 16, 24, 32, 48, 64 px, expressed in rem.
- **Radius:** 6 for inputs, 10 for cards, full for pills (`--radius-control`, `--radius-card`, `--radius-pill`).
- **Elevation:** two levels, `--shadow-1` and `--shadow-2`, for layers that float above the page. Prefer borders. Floating layers use `color.surface.raised`.
- **Motion:** 120 ms and 200 ms (`--motion-fast`, `--motion-base`); no essential motion; reduced-motion settings turn it off.
- **Target size:** 44 × 44 px by default. WCAG 2.2 AA requires at least 24 × 24 px, with exceptions.

## Management

[tokens.css](../../apps/web/src/styles/tokens.css) is the one source in code. Each colour is written once, as `light-dark(light, dark)`. Dots in the names above become hyphens, as in `--color-text-muted`. An automated test ([contrast.test.ts](../../apps/web/src/styles/contrast.test.ts)) recalculates contrast for every pair in the table above from the token file itself, including single-value tokens such as the header.

`npm run lint` rejects raw colours anywhere in the web app outside `tokens.css`, including Tailwind values such as `text-[#ff0000]`. Tailwind classes are built only from these tokens ([tailwind.css](../../apps/web/src/styles/tailwind.css)): `bg-surface`, `text-text-muted`, `p-4`, `rounded-card`. Tailwind's own colours and reset are not included, so `bg-red-500` does nothing. Brand colours are available to Tailwind as `bg-brand-pink` and similar, for brand moments only. Developer builds show every token, the brand colours and the gradient at `/gallery`.

Component styles in `app.css` sit in a lower cascade layer than Tailwind utilities, so a utility class on an element can adjust a component's style.

The theme select in the header stays a native `<select>`. It is accessible on every platform, and a React Aria select would add about 25 KB to every page (ADR 0004). Tenant and event colours will override a small set of these variables inside their own section of a page, never at the root.
