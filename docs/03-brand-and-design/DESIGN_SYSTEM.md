# Design system

**Status:** Proposed structure. Built in Phase 02; see [PHASE_02_PLAN](../07-development/PHASE_02_PLAN.md). What exists and what is deferred: [coverage](#coverage-of-p003-17). Values are in [DESIGN_TOKENS](DESIGN_TOKENS.md).

## Layers

1. **Tokens:** brand, semantic, component.
2. **Primitives:** text, box, stack, icon, button, field.
3. **Patterns:** data register, form step, filter bar, stat tile, status badge, empty state.
4. **Layouts:** organizer shell, console shell, public page, checkout, scanner.

A component enters the system when two screens need it. Single-use pieces stay with their feature.

## Component groups

The full plan. What is built, and what waits for a screen that needs it, is under [coverage](#coverage-of-p003-17).

| Group | Components |
|---|---|
| Actions | Button, icon button, link, menu |
| Forms | Text, number, money, phone, date and time with timezone, select, combobox, checkbox, radio, switch, file upload, field error, form summary |
| Feedback | Toast, inline alert, dialog, drawer, progress, skeleton |
| Navigation | Top bar, sidebar, bottom bar, tabs, breadcrumb, pagination, skip link |
| Data | Data register, card list, stat tile, status badge, description list, chart container |
| Brand | Logo, theme switch |

Every component documents its purpose, states, keyboard behaviour, accessible name, mobile behaviour, and light and dark appearance. `npm run check:docs` fails when a component exported from `apps/web/src/shared/` is not named in this document.

### What holds for all of them

So that the tables below need only say what is particular:

- **Themes:** colours come from tokens, so every component follows the light or dark theme. Contrast tests cover both.
- **Touch:** controls are at least 44px high.
- **Focus:** the same visible ring everywhere; it does not depend on colour alone.
- **Names:** visible text is the accessible name, unless a table says otherwise. Icons are hidden from screen readers.
- **High contrast:** in Windows contrast themes our colours, backgrounds and shadows are replaced. Anything they alone express is drawn again in system colours (end of `app.css`). Add new components there if they use a background or shadow to mean something.
- **Motion:** stops when the visitor asks for reduced motion.
- **Width:** works from 320px, with text 40% longer than English.
- **Samples:** every state can be seen in the gallery (`/gallery`) or a layout preview, in developer builds.

## Page frame

| Component | Use | Accessible name and keyboard | Notes |
|---|---|---|---|
| `Layout` | Public pages: skip link, header, page, footer, toasts | The skip link is the first stop and moves to the main content | Takes menu and footer links as data; with none, shows neither |
| `Page` | An ordinary page | One `h1`, also the browser title | Wraps `Main` |
| `Main` | A page that arranges its own heading, such as the proposed homepage | The `main` landmark; receives focus after navigation | Without it a page has no margins and the skip link leads nowhere, so a browser test checks every layout for it |
| `NotFoundPage` | An unknown address | "Page not found", with a link home | |
| `LegalText` | The words of a legal document, in the console and on the public pages | Paragraphs split on blank lines, line ends kept, at a readable measure; plain text, so nothing typed becomes markup | Wraps at 320px |
| `ErrorPage` | A page that failed to load or draw | A heading and a link home | Never shows technical detail. The link reloads the app, to clear the fault |
| `Logo` | The approved logo | "Tick'Events" | Dark surfaces only (D-017). Keeps its proportions |
| `ThemeSelect` | Auto, light or dark | Named "Theme"; a native select | Remembered on the device |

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

**Built in P02-M11** (`apps/web/src/shared/ui/chart.tsx`, `metric.tsx`):

| Component | Use | Notes |
|---|---|---|
| `MetricGrid`, `MetricCard` | Headline figures | Title, value, supporting figure, trend, explanation and an optional small visual. The caller formats the value with its currency. A trend states the change and the comparison period in words; the arrow only repeats it. `tone` says whether the change is welcome, separately from its direction: more refunds is up, and bad. With no data, the value says so; never a zero that was not counted |
| `ChartContainer` | The frame around every chart | A figure named by its title, with a summary sentence, an optional legend, the drawing, and "Show as a table" with the same data. Loading and empty states. Screen readers get the sentence and the table; the drawing is hidden from them |
| `BarChart` | Comparing a few amounts of one thing | Horizontal bars from zero, in one colour (`color.chart`), so long names fit on a phone. Every value is printed beside its bar, so there is no tooltip: nothing is hidden from touch or keyboard users |

`Figure` (`figure.tsx`) shows a formatted amount that may be too long for its box. It wraps between groups of digits, never inside one, where it could be misread. Metric cards, event cards and the sample register use it.

There is no chart library: these bars are plain HTML. Choose a library, and a palette for several series checked for colour blindness, when a report needs a line chart or more than one series (P09 onward).

## Forms (P02-M4)

Code is in `apps/web/src/shared/forms/`. React Hook Form holds values; Valibot schemas check them and turn what was typed into what is stored. The backend checks again and decides.

| Field | Stores | Notes |
|---|---|---|
| `TextField` | Text | `type`, `autoComplete` and `inputMode` set per use |
| `SelectField` | A value from a list | Native `<select>` |
| `TextAreaField` | Several lines of text, such as a message | `rows` (5 by default) and `maxLength` set per use; the person's line breaks are kept when shown (`.message-body`) |
| `CheckboxField` | true or false | `isSwitch` gives `role="switch"` for settings that apply at once |
| `RadioGroupField` | One value | Fieldset and legend; arrow keys move between choices |
| `CheckboxGroupField` | A list of values | Fieldset and legend; Tab moves between choices, Space picks one. Given `groups`, each group of choices is a fieldset of its own, with its label as the legend |
| `TimedChoicesField` | Choices, each for good or until a time, through `timedChoices` | A checkbox per choice. Once ticked, a date and a time field show below it, both optional; leave both empty for no end. Times are in the person's own zone, which the field names. Ends in the past, or with only a date or only a time, are refused |
| `PasswordField` | The text as typed | A button shows or hides it and is named after the field ("Show Password"). Pasting and password managers work. Say whether it is a current or a new password |
| `MoneyField` | Whole minor units, through `moneyAmount` | Currency is required, never assumed. Reads the user's locale ("1.234,50" in German) by moving the decimal point in the text, never by floating-point arithmetic. Decimal places come from the currency (0 for UGX, 3 for KWD), and a test checks they match the backend's table |
| `PhoneField` | E.164, through `phoneNumber` | Country list in the user's language with calling codes; no default country. A number starting with + needs no country |
| `EventTimeField` | Local date and time, IANA zone and UTC instant, through `eventTime` | Times the clocks skip or repeat are refused with a reason (D-123) |

**Names and keyboard.** Each field's visible `label` is its name; its description and error are read with it. `isOptional` adds "(optional)" to the label; everything else is required. All are native controls, so Tab, Space, Enter and the arrow keys behave as the browser defines, and phones show their own pickers. `MoneyField` sets a number keyboard, and `PhoneField` and `EventTimeField` group their controls under one legend.

**The form itself.** `Form` connects the fields and shows the error summary. Give its submit button `isPending` while sending: a pending button ignores further presses, including Enter in a field.

**Errors.**

- A field is checked when it is left, then on each change until it is right.
- Errors sit between the label and the control, with an icon as well as colour, and the control is described by them.
- A failed submit shows "There is a problem" with a link to each field and moves focus there, so screen readers read the list.
- Messages say how to put the mistake right.

**Editing and steps (P02-M11).**

| Component | Use | Behaviour |
|---|---|---|
| `EditForm` | Changing a saved record | Save works only when something changed; otherwise it stays in the tab order and is described by "Nothing to save". "All changes saved" appears only after the save succeeds. A failed save keeps every change and says so in an alert. Anything typed while a save is under way stays unsaved. "Discard changes" puts back the saved values and moves focus to Save. Leaving for another page asks first, with focus on Cancel; closing or reloading the tab uses the browser's own question. On phones the save bar stays at the bottom of the screen, and fields scroll clear of it |
| `FormSteps` | A form too long for one screen | "Step 2 of 3" and a heading that takes focus on each change. Continue checks only this step and moves to its first mistake; Enter in a field continues too. Back never checks and never loses an answer. If the final check finds a mistake on an earlier step, its link in the error summary opens that step and focuses the field |

A form that is sent only once (checkout, registration) uses `Form`, not `EditForm`.

**Not yet built:** combobox (GAP-026: navigation did not need one; the time-zone list, about 400 entries, is the first candidate) and file upload (with storage, which has no decision yet).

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

| Component | Use | Screen reader | Keyboard and focus |
|---|---|---|---|
| `Loading` | A page or section still loading, when its shape is unknown | A "Loading…" status | Not focusable |
| `ServiceUnavailable` | The service cannot be reached | The cause in words, with a reference to quote to support | "Try again" is a normal button |
| `ToastRegion` | Holds the toasts; once per layout | Named region | Reached with Tab while a toast is showing |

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

## Public pages and record details (P02-M11)

| Component | Use | Notes |
|---|---|---|
| `Hero` | The top of a public page | One `h1`, a short brand band, a sentence and optional actions. Offer an action only when it works |
| `FeatureGrid` | What the product does | Icon, heading, sentence. Describe only what exists, or label it as planned |
| `EventCard` | One event in a discovery list | The title is the link and the whole card is its target. The time is shown in the event's own time zone, with the zone named. "From …" or "Free"; no price when not on sale. A neutral icon stands in for a missing picture (GAP-003) |
| Footer groups (`Layout footer`) | Legal, contact and support links | Each group is a named `nav`. The real site passes none until the pages exist |
| `Tabs` | Sections of one record | React Aria tabs from 40rem; on phones a labelled select, and the open section is kept when the width changes. Use links when a section needs its own address |
| `DescriptionList` | A record's facts | A missing value says "Not provided" |

The proposed homepage, with the P003 §11 wording, is at `/preview/public` in developer builds. Its features are labelled as planned and its events as invented. It offers no sign-in, account or event creation, because none exists. The live home page is unchanged.

## Coverage of P003 §17

P003 asks for components "progressively according to actual application needs", without unused abstractions. Not built yet, and when they are due:

| Component | Waits for |
|---|---|
| Password input | Sign-in (P03) |
| Avatar | Accounts (P03) |
| Text area, number input | The first form that needs one (event setup, P05); money already has its own field |
| File upload | The storage decision, then event images |
| Multi-select, combobox | The first long list (GAP-026) |
| Activity timeline | The audit log |
| Tooltip, popover | A case that visible text cannot serve; neither works well by touch |
| Accordion | A page with enough sections; the browser's own `<details>` covers single cases |
| Context menu | Not planned: right-click has no touch or keyboard equivalent. `ActionMenu` does this job |
| Chart library, several series | The first report that needs them |
| Social sharing metadata | A public address and real public pages (P07) |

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

**Added in P02-M11:**

- `selection` adds a checkbox to each row or card, "Select all on this page", and a bar with the count, the actions for the chosen rows and "Clear selection". "All" never means rows the person has not seen. The choice is kept across pages; the caller clears it when filters change, so nobody acts on rows they can no longer find. The backend still authorizes every row of a bulk action.
- `error` replaces the rows when they could not be loaded, so a failure never looks like an empty register.

**Keyboard and names:** the register's `label` names its table, list and scroll area. `rowLabel` names each row's checkbox and details button ("Select SMP-1001"), so they are not read as a list of identical buttons. Sort buttons, filters, "Columns" and page buttons are all Tab stops; Previous and Next are unavailable at the ends. In the filter side panel on phones, Escape closes it and focus returns to "Filters".

The register never sorts, filters or pages data itself: the caller does, usually through the API. Amounts in different currencies are not sorted against each other.
