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
| Brand | Logo, theme switch |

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

## Forms (P02-M4)

Code is in `apps/web/src/shared/forms/`. React Hook Form holds values; Valibot schemas check them and turn what was typed into what is stored. The backend checks again and decides.

| Field | Stores | Notes |
|---|---|---|
| `TextField` | Text | `type`, `autoComplete` and `inputMode` set per use |
| `SelectField` | A value from a list | Native `<select>` |
| `CheckboxField` | true or false | `isSwitch` gives `role="switch"` for settings that apply at once |
| `RadioGroupField` | One value | Fieldset and legend; arrow keys move between choices |
| `MoneyField` | Whole minor units, through `moneyAmount` | Currency is required, never assumed. Reads the user's locale ("1.234,50" in German) by moving the decimal point in the text, never by floating-point arithmetic. Decimal places come from the currency (0 for UGX, 3 for KWD), and a test checks they match the backend's table |
| `PhoneField` | E.164, through `phoneNumber` | Country list in the user's language with calling codes; no default country. A number starting with + needs no country |
| `EventTimeField` | Local date and time, IANA zone and UTC instant, through `eventTime` | Times the clocks skip or repeat are refused with a reason (D-123) |

**Errors.**

- A field is checked when it is left, then on each change until it is right.
- Errors sit between the label and the control, with an icon as well as colour, and the control is described by them.
- A failed submit shows "There is a problem" with a link to each field and moves focus there, so screen readers read the list.
- Messages say how to put the mistake right.

**Not yet built:** combobox (GAP-026: navigation did not need one; the time-zone list, about 400 entries, is the first candidate) and file upload (with storage, which has no decision yet). Until P02-M8, the formatting locale comes from the browser (`shared/locale.ts`).

## Feedback (P02-M5)

| Component | Use | Screen reader | Keyboard and focus |
|---|---|---|---|
| `Dialog` | A short task over the page | A dialog named by its title | Focus moves in and cannot leave; Escape, the close button or a click outside closes it; focus returns to the opener |
| `ConfirmDialog` | Before an action that cannot be undone | An alert dialog | Focus starts on Cancel; a click outside does nothing and keeps focus inside |
| `Drawer` | Filters, details or a longer task beside the page | A dialog | As `Dialog`; comes from the end edge |
| `showToast` | A short confirmation after an action | Polite live region; errors use an assertive one | Has a dismiss button; at most three; stays 6 seconds plus reading time, and pauses while the pointer or focus is on it |
| `InlineAlert` | A message about this page or section, next to its cause | Silent on page load; with `announce`, a status, or an alert for errors | Not focusable |
| `ProgressBar` | Known or unknown amount of work | A progress bar whose value is stated in words ("30%", "3 of 8 files") | Not focusable |
| `Skeleton` | Shapes while content loads | One "Loading…" status | Hidden shapes |
| `EmptyState` | A list or page with nothing yet | Heading and text | The next step, if any, is a normal button |

Dialogs are full screen below 40rem and centred above, as RESPONSIVE_DESIGN requires; side panels are full width on phones. Tones always pair colour with an icon and a bar. Motion stops when reduced motion is asked for; an unknown-length progress bar then shows as a still, faded full bar, so it never looks part-done. Dialogs use React Aria and load only with screens that use them; the toast region is on every page, so it is listening before the first message.

A toast never carries the only copy of something that needs action. Put errors next to their cause.

## Layouts and navigation (P02-M7, P02-M10)

Code is in `apps/web/src/shared/layout/`. Menus take their items as data and list only what is built and allowed: no dead links. Hiding an item is a convenience; the backend decides what a person may do.

| Layout | Below 40rem | 40 to 60rem | Above 60rem |
|---|---|---|---|
| Public site (`PublicHeader`) | Top bar; links behind a Menu button (`aria-expanded`; Escape closes and returns focus) | Same | Links in the bar |
| Organizer workspace (`AppShell variant="workspace"`) | Bottom bar of four destinations plus More, which opens every group in a side panel | Icon rail: icon over a short label | Grouped sidebar |
| Owner console (`AppShell variant="console"`) | Dark top bar with the logo and a Menu button | Dark icon rail | Dark sidebar |
| Attendee portal (`AttendeeShell`) | Dark top bar with the logo; bottom bar of at most five destinations, no More | Tab row under the header | Same; one 44rem column |
| Scanner (`ScannerShell`) | Dark bar: back, "Scanner", connection state, theme; event, gate and session underneath. No menu | Same, one 40rem column | Same |

- The current page is marked with `aria-current="page"`, a bar and bold text, not colour alone.
- After navigation, focus moves to the main content, as a full page load would.
- The workspace name is always in the header.
- The bottom bar sits above the safe area, and the page is padded so the bar never covers its end.
- The real public site has no menu yet, because no public pages exist.
- On desktops the workspace and console sidebar collapses to the icon rail with the "Side menu" button (`aria-expanded`). Every destination and its label stay reachable, and the choice is remembered on the device (`useStoredFlag`, for interface preferences only).
- Menu items carry a stable `id` (the module id M01 to M20 in the workspace; `X05.*` in the console, `X02.*` in the attendee portal) and an optional `permission` for permission-aware menus later. Groups have ids too. Renaming or regrouping never changes an id.
- `PageHeader` gives a page its breadcrumbs (`Breadcrumbs`: a `nav` named "Breadcrumb", links for the trail, `aria-current="page"` on the last step, which is not a link), the one `h1`, a description and an actions area that wraps under the heading on phones.
- The workspace sidebar ends with a quiet "Powered by Tick'Events" line (`PoweredBy`), text only. The organizer's name stays the main identity.
- A contextual right panel uses the existing side panel (`Drawer`, P02-M5).
- Header controls that are not built (workspace switcher, search, notifications, profile) and page actions appear only in the developer previews, as dashed, labelled placements that are text, not controls.
- The scanner has `NetworkStatus` (the browser's connection, in words and an icon) and `AdmissionResult`. A result fills the width with an icon, one instruction ("Admit" or "Do not admit"), a reason and colour. Only admit is green; every refusal is red with its reason; "Already used" names the earlier time and gate and says a supervisor may override (D-230). With no connection it shows "No connection" in neither colour and never admits (ACCESS_CONTROL). The scanner has no camera and validates nothing until Phase 10 (D-012).
- Developer builds show each layout, with the proposed module lists as sample menus, at `/preview/public`, `/preview/workspace`, `/preview/console`, `/preview/attendee` and `/preview/scanner`. Scanner results there are chosen by hand and labelled "Demonstration: not a real result".

## Text (P02-M8)

Every word a person reads or hears comes from the catalogues in `apps/web/src/shared/i18n/`, through `t()`. See [GLOBALIZATION](../04-architecture/GLOBALIZATION.md#interface-text).

- Write messages whole, with placeholders: `Showing {first, number} to {last, number} of {total, number}`, never pieces joined in code.
- Counts use plural forms: `{max, plural, one {# character} other {# characters}}`.
- Markup inside a message uses tags, such as `Reference: <code>{reference}</code>`, shown with `tRich()`.
- Content from people (event names, buyer names) is data, not interface text.
- Layouts must allow text 40% longer than English. Check with `?locale=en-XA` in a developer build.

## Icons

Lucide line icons (D-122): 24px grid, 2px stroke, round ends. Import them only from `apps/web/src/shared/ui/icons.ts`, which lists the approved set; add an icon there when a screen needs it. Icons are hidden from screen readers by default. An icon that carries meaning sits next to visible text or inside a named control.

## Actions (P02-M3)

| Component | Use | Keyboard | Accessible name | Notes |
|---|---|---|---|---|
| `Button` | Does something on this page. Variants: primary, secondary, quiet, danger | Tab, Enter, Space | Its text | Native `<button>`, so pages with only buttons load no building-block library. `type="button"` unless set |
| `Button` pending | Work under way | Stays focused | The pending label, for example "Saving…" | `aria-disabled`; presses and form submission are ignored; spinner is still when motion is reduced |
| `Button` disabled | Unavailable for an obvious reason | Leaves the tab order | Its text | Native `disabled` |
| `Button` with `disabledReason` | Unavailable for a reason the user needs | Stays in the tab order | Its text, described by the reason | The reason is visible beside the button |
| `IconButton` | A compact action | Tab, Enter, Space | `label`, required | 44 × 44px square |
| `TextLink` | Goes to another page in the app | Tab, Enter | Its text | Underlined |
| `ExternalTextLink` | Goes to another site | Tab, Enter | Its text, plus "(opens in a new tab)" when it does | `rel="noopener noreferrer"`; same tab unless asked |
| `ButtonLink` | A main call to action that navigates | Tab, Enter | Its text | Looks like a button, behaves like a link |
| `ActionMenu` | A list of actions behind a button | Enter, Space or Down opens; arrows move; Enter chooses; Escape closes; focus returns to the button | `label`; icon-only triggers use it as the name | React Aria; loads only with screens that use it. Unavailable items are announced and skipped. Destructive items use the danger colour and say what they do |

Every action keeps the 44px target, the focus ring, and a cue other than colour for its state. The gallery shows all of them, in both themes.

## Data registers

| Width | Presentation |
|---|---|
| Narrow | Cards showing the identifier, status, main value and one main action |
| Medium | Priority columns, with the rest behind row details |
| Wide | Full table with sorting, filters and column selection |

Horizontal scrolling is allowed only inside the table container, with a visible cue and a fixed first column. The container must be reachable by keyboard.

**Built in P02-M6** (`apps/web/src/shared/register/`):

| Component | Notes |
|---|---|
| `DataRegister` | Columns declare a `role` (identifier, status, value) and `priority`. Below 40rem: a card list showing the identifier, status, value and the row's action. To 60rem: identifier, status, value and priority columns, plus a "Details for …" button per row (`aria-expanded`) that shows the rest. Above: every column, a "Columns" menu (React Aria; the identifier cannot be hidden) and sortable headers with `aria-sort`. The scroll area is a labelled region with `tabindex="0"`; when the table is wider than it, a sentence says so and describes the region. Long text wraps inside cells of 8 to 20rem. Only one layout is in the page at a time |
| `StatusBadge` | Text plus an icon whose shape differs by tone; labels come from the caller |
| `FilterBar` | Inline from 40rem; below, a "Filters (n)" button opens a full-height side panel |
| `Pagination` | "Showing 6 to 10 of 12" (announced politely), "Page 2 of 3", Previous and Next |

The register never sorts, filters or pages data itself: the caller does, usually through the API. Amounts in different currencies are not sorted against each other.
