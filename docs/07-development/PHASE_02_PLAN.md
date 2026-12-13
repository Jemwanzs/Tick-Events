# Phase 02 plan: brand identity, design system and application experience

**Status:** Approved 2026-12-13 (D-018). P02-M1 merged to `main` (pull request #3; D-121 approved). P02-M2 merged (pull request #4): complete tokens; the logo stays as approved until vector and light versions arrive (GAP-001). P02-M3 merged (pull request #5). P02-M4 merged (pull request #7; D-123 and D-124 approved): form fields, error summary, and money, phone and time fields that assume no country. Combobox and file upload are deferred to P02-M7 and the storage decision. P02-M5 merged (pull request #9). P02-M6 merged (pull request #10). P02-M7 merged (pull request #11): public, workspace and console layouts, previewed with sample menus in developer builds. P02-M8 in review: translation with React Intl, text in catalogues, a pseudo-language for text 40% longer.

## Objective

One accessible set of components and page layouts that every later phase uses, proven in light and dark modes from 320 to 1920 px.

## Scope

**In:** logo versions, full token set, component library, page layouts for three audiences, navigation, translation setup, component gallery.

**Out:** sign-in, tenant data, real dashboards, event pages, invented business figures. Layouts are shown only in the component gallery, with sample content labelled as sample. They are not linked from the site.

## Decisions needed first

| ID | Decision | Recommendation |
|---|---|---|
| D-234 | Should interface colours follow the new logo? | Approved: keep brown and cream; logo colours stay in the logo |
| GAP-001 | Vector logo, and light and single-colour versions | Owner supplies them; otherwise the logo stays on dark surfaces |
| D-109 | Derived and dark colours | Approved |
| D-110 | Styling approach | Approved: Tailwind CSS over the existing CSS variables |
| New libraries | Accessible primitives, translation, forms | Evaluate in M1 and submit for approval before use |

## Milestones

| ID | Content | Done when |
|---|---|---|
| P02-M1 | Library evaluation and choices; gallery; lint rule against raw colours | Choices approved; gallery runs locally and is absent from normal builds |
| P02-M2 | Logo, icons, complete tokens, type scale, theme select | Approved files are in place, or the gap is recorded |
| P02-M3 | Buttons, links, menus, icons | Every state works by keyboard, touch and screen reader |
| P02-M4 | Form fields, validation messages, form summary. Money, phone and date fields assume no country | Errors are linked to fields and announced |
| P02-M5 | Dialog, drawer, toast, inline alert, progress, skeleton, empty state | Focus is trapped and returned; messages are announced |
| P02-M6 | Data register: cards on phones, columns on tablets, full table on desktops; pagination, filters, status badges | RSP-8 passes with long names and large amounts |
| P02-M7 | Layouts and navigation: public site, organizer workspace, owner console | Each works from 320 to 1920 px, by touch and by keyboard |
| P02-M8 | Translation setup; existing text moved; text 40% longer tested | No user-facing text in components |
| P02-M9 | Documentation and completion report | Acceptance criteria below are evidenced |

## Navigation

| Layout | Phone | Tablet | Desktop |
|---|---|---|---|
| Public site | Top bar with a menu | Top bar | Top bar with links |
| Organizer workspace | Bottom bar of five, plus a full menu | Icon rail | Sidebar |
| Owner console | Top bar with a menu | Icon rail | Sidebar, visibly different from the workspace |

Hiding a menu item is a convenience. The backend decides what a person may do.

## Testing

- Component tests for behaviour and states.
- Browser tests of the gallery in three browsers, all matrix widths, both themes, with automated accessibility checks.
- By hand: keyboard in real Safari, one screen reader on desktop and one on a phone, 200% text, high-contrast mode.
- First-load JavaScript at or below 150 KB compressed. It is about 122 KB after P02-M8, so each library is measured before it is accepted.

## Acceptance criteria

- **P02-A1** Every component documents its purpose, states, keyboard behaviour and accessible name.
- **P02-A2** RSP-1 to RSP-10 pass for every layout.
- **P02-A3** Applicable accessibility criteria pass. Automated checks alone are not enough.
- **P02-A4** No raw colour outside the token file, enforced by lint.
- **P02-A5** No user-facing text outside the translation files.
- **P02-A6** No dead control, invented figure or unlabelled sample in a normal build.
- **P02-A7** The size budget is met.
- **P02-A8** Phase 01 tests still pass.

## Risks

| Risk | Response |
|---|---|
| Artwork arrives late | One logo component and one asset folder to change |
| Library adds too much JavaScript | Measure in M1; reject or load on demand |
| Too many components, unused later | Build only what P03 to P06 need; add others with their feature |
