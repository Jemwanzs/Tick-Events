# Design system

**Status:** Proposed structure. Built in Phase 02; see [PHASE_02_PLAN](../07-development/PHASE_02_PLAN.md). Phase 01 has only a page frame, logo, theme select, loading message and service-unavailable message. Values are in [DESIGN_TOKENS](DESIGN_TOKENS.md).

## Layers

1. **Tokens:** brand, semantic, component.
2. **Primitives:** text, box, stack, icon, button, field.
3. **Patterns:** data register, form step, filter bar, stat tile, status badge, empty state.
4. **Layouts:** organizer shell, console shell, public page, checkout, scanner.

A component enters the system when two screens need it. Single-use pieces stay with their feature.

## Phase 02 component set

| Group | Components |
|---|---|
| Actions | Button, icon button, link, menu |
| Forms | Text, number, money, phone, date and time with timezone, select, combobox, checkbox, radio, switch, file upload, field error, form summary |
| Feedback | Toast, inline alert, dialog, drawer, progress, skeleton |
| Navigation | Top bar, sidebar, bottom bar, tabs, breadcrumb, pagination, skip link |
| Data | Data register, card list, stat tile, status badge, description list, chart container |
| Brand | Text wordmark placeholder, theme switch |

Every component documents its purpose, states, keyboard behaviour, accessible name, mobile behaviour, and light and dark appearance.

## Required states

Default, hover, focus-visible, active, disabled, loading, error, empty, read-only. Disabled actions explain why when the reason is not obvious.

## Themes

- Light and dark follow the system setting, with a user override. It is saved in the browser now, and to the account from P03.
- The chosen theme applies before first paint, to avoid a flash.
- The theme is separate from organizer event branding. Public event pages combine the visitor's theme with the organizer's accent colour, after a contrast check.

## Status badges

Every status uses text plus an icon or shape, never colour alone. Labels come from the state lists in [DATA_DICTIONARY](../04-architecture/DATA_DICTIONARY.md).

## Charts

- Start with a short text summary.
- Offer the same data as a table.
- Do not depend on colour alone to separate series.
- Label axes with the currency and units.

## Icons

One consistent line-icon set, chosen in Phase 02 under the [dependency policy](../07-development/DEPENDENCY_POLICY.md). Icons that carry meaning have a text alternative.

## Data registers

| Width | Presentation |
|---|---|
| Narrow | Cards showing the identifier, status, main value and one main action |
| Medium | Priority columns, with the rest behind row details |
| Wide | Full table with sorting, filters and column selection |

Horizontal scrolling is allowed only inside the table container, with a visible cue and a fixed first column. The container must be reachable by keyboard.
