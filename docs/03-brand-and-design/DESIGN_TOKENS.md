# Design tokens

**Status:** The brand palette is Approved as the initial baseline (D-108). Derived and dark-theme values are Approved (D-109, D-018). Every token below is implemented in [tokens.css](../../apps/web/src/styles/tokens.css) (P02-M2). The type, spacing, radius, elevation and motion values are working values from the approved Phase 02 plan; they can still be tuned.

## Brand palette

| Token | Name | Hex |
|---|---|---|
| `brand.primary` | Espresso Brown | #39271E |
| `brand.secondary` | Signature Brown | #795039 |
| `brand.background` | Warm Cream | #F5EBDD |
| `brand.surface` | Soft Ivory | #FFFAF3 |
| `brand.accent` | Caramel | #B88760 |
| `brand.border` | Warm Sand | #DCC5AE |

The supplied brand boards use different values: #5A2E1A, #A6693A, #D9B382 and #FFF7E8 on board 01, and a wider set led by #5B3A1E and #C9A46A on board 02. The P001 palette is treated as authoritative.

## Measured contrast

Calculated with the WCAG relative luminance formula on 2026-12-12. Text needs 4.5:1, or 3:1 when large. Essential interface graphics need 3:1.

| Foreground | On Ivory | On Cream | On Espresso |
|---|---:|---:|---:|
| Espresso | 13.64 | 12.01 | n/a |
| Signature | 6.70 | 5.90 | 2.04 |
| Caramel | 3.03 | 2.67 | 4.4996 |
| Sand | 1.60 | 1.41 | 8.52 |
| Cream | 1.14 | n/a | 12.01 |

**Rules that follow**

1. Espresso and Signature are safe for text on light surfaces.
2. Caramel is not a body text colour. It fails on ivory and cream, and misses 4.5:1 on espresso by a hair. Use it for decoration and fills.
3. Text on a caramel fill uses #2A1C15 (5.23:1), not Espresso (4.4996:1) and not cream (2.67:1).
4. Sand borders are decorative only. Input outlines need a darker border.
5. Signature is not visible enough on espresso (2.04:1). Do not use it in dark mode for text, icons or focus.

## Semantic tokens (Approved, D-109)

Components use these names, never the brand values.

| Token | Light | Dark |
|---|---|---|
| `color.bg` | #F5EBDD | #2A1C15 |
| `color.surface` | #FFFAF3 | #39271E |
| `color.surface.raised` | #FFFAF3 | #463228 |
| `color.text` | #39271E | #F5EBDD |
| `color.text.muted` | #795039 | #DCC5AE |
| `color.link` | #795039 | #DCC5AE |
| `color.border` (decorative) | #DCC5AE | #795039 |
| `color.border.input` | #9A7355 | #A07C62 |
| `color.action.bg` / `.text` | #39271E / #FFFAF3 | #B88760 / #2A1C15 |
| `color.focus` | #795039 | #F5EBDD |
| `color.danger.bg` / `.text` | #A8321F / #FFFAF3 | #F2A092 / #2A1C15 |
| `color.action.hover` | #57402F | #C99A74 |
| `color.danger.hover` | #8F2A1A | #F6B5AA |
| `color.header` / `.focus` | #2A1C15 / #F5EBDD | The same |
| `color.success` | #2F6B3C | #8CCB98 |
| `color.warning` | #8A5A00 | #E8B95A |
| `color.error` | #A8321F | #F2A092 |
| `color.info` | #2B5C8A | #9CC4EA |

Measured on the surfaces above, every light status colour is at least 5.03:1 and every dark one at least 5.85:1. Input borders are at least 3.18:1. Links also need an underline or another cue besides colour. The danger pair repeats the error and action-text values under its own name, so the contrast test checks destructive buttons directly. Hover colours are tokens too: fading a button with opacity let the page show through and dropped dark-mode contrast to 4.49:1 (found by WebKit in CI, P02-M7).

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

[tokens.css](../../apps/web/src/styles/tokens.css) is the one source in code. Each colour is written once, as `light-dark(light, dark)`. Dots in the names above become hyphens, as in `--color-text-muted`. An automated test recalculates contrast for every text, focus and input pair.

`npm run lint` rejects raw colours anywhere in the web app outside `tokens.css`, including Tailwind values such as `text-[#ff0000]`. Tailwind classes are built only from these tokens ([tailwind.css](../../apps/web/src/styles/tailwind.css)): `bg-surface`, `text-text-muted`, `p-4`, `rounded-card`. Tailwind's own colours and reset are not included, so `bg-red-500` does nothing. Developer builds show every token at `/gallery`.

Component styles in `app.css` sit in a lower cascade layer than Tailwind utilities, so a utility class on an element can adjust a component's style.

The theme select in the header stays a native `<select>`. It is accessible on every platform, and a React Aria select would add about 25 KB to every page (ADR 0004). Tenant and event colours will override a small set of these variables inside their own section of a page, never at the root.
