# Phase 02 plan: brand identity, design system and application experience

**Status:** Approved 2026-12-13 (D-018). P02-M1 merged to `main` (pull request #3; D-121 approved). P02-M2 merged (pull request #4): complete tokens; the logo stays as approved until vector and light versions arrive (GAP-001). P02-M3 merged (pull request #5). P02-M4 merged (pull request #7; D-123 and D-124 approved): form fields, error summary, and money, phone and time fields that assume no country. Combobox and file upload are deferred to P02-M7 and the storage decision. P02-M5 merged (pull request #9). P02-M6 merged (pull request #10). P02-M7 merged (pull request #11): public, workspace and console layouts, previewed with sample menus in developer builds. P02-M8 merged (pull request #12): translation with React Intl, text in catalogues, a pseudo-language for text 40% longer. P02-M9 merged (pull request #15): the interface follows the TE palette (values approved, D-125 and D-025; every contrast pair passes) and the full icon set is generated from the approved master. P02-M10 merged (pull request #16): attendee portal and scanner shells; workspace and console menus regrouped to P003 §13 and §14 with stable ids; collapsible sidebar, breadcrumbs and page header. P02-M11 merged (pull request #17): editing forms with unsaved-change protection, forms in steps, row selection and bulk actions, metric cards, chart frame, tabs, record details, and the public hero, feature and event cards. P02-M12 merged (pull request #18): Event Design Studio patterns, and every shared component documented and checked. P02-M13 merged (pull request #19): wider acceptance checks, screenshots, the [completion report](PHASE_02_REPORT.md) and the [Phase 03 plan](PHASE_03_PLAN.md). Phase approved 2026-12-17 with the manual checks open (D-027, GAP-032). **Extended on 2026-12-14 by Development Prompt 003 (D-024):** revised brand colours, attendee and scanner shells, more components and a fuller completion report. See the [amendment](#amendment-development-prompt-003).

## Objective

One accessible set of components and page layouts that every later phase uses, proven in light and dark modes from 320 to 1920 px.

## Scope

**In:** logo versions, full token set, component library, page layouts for five audiences (public, organizer workspace, attendee portal, scanner, owner console), navigation, translation setup, component gallery.

**Out:** sign-in, tenant data, real dashboards, event pages, invented business figures. Layouts are shown only in the component gallery, with sample content labelled as sample. They are not linked from the site.

## Decisions needed first

| ID | Decision | Recommendation |
|---|---|---|
| D-234 | Should interface colours follow the new logo? | Superseded by D-024: the interface follows the logo's palette. Values are proposed (D-125) |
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
| P02-M9 | Revised brand colours and asset set (P003 §3 to §6) | Contrast tests pass in both themes; icon sizes generated from the approved master; owner decides D-125 |
| P02-M10 | Application shells: attendee portal and scanner added; workspace and console extended and regrouped (P003 §10 to §16) | Each works from 320 to 1920 px, by touch and by keyboard; previews labelled |
| P02-M11 | Components the shells need (P003 §17 to §21), and the public hero, feature and event cards (P003 §11) | Same standard as P02-M3 to M6 |
| P02-M12 | Event Design Studio preparation (documentation only) and a component documentation pass (P003 §23, P02-A1) | Patterns documented; every component documented |
| P02-M13 | Verification, screenshots, completion report and the Phase 03 plan (P003 §29, §34) | Acceptance criteria below are evidenced; work stops for approval |

## Amendment: Development Prompt 003

Received 2026-12-14 and recorded as D-024. P003 restates Phase 02 and adds to it. Work already merged (P02-M1 to M7) meets the parts it repeats and is kept; nothing is rebuilt. The section map is in the [prompt register](../10-project-governance/PROMPT_REGISTER.md#p003-section-map).

| P003 milestone | Covered by |
|---|---|
| 02.1 Brand asset audit | P02-M2 (logo in place, GAP-001); P02-M9 finishes the asset set and removes conflicting references |
| 02.2 Tokens and themes | P02-M2 (done); P02-M9 moves the colours to the revised palette |
| 02.3 Core components | P02-M3 to M6 (done); P02-M11 adds the rest that the shells use |
| 02.4 Application shells | P02-M7 (three shells, done); P02-M10 (attendee portal, scanner, extensions) |
| 02.5 Navigation and data patterns | P02-M6, M7 (done); P02-M10 and M11 (breadcrumbs, page headers, analytics cards) |
| 02.6 Verification and documentation | P02-M8 (translation); P02-M12 and M13 |

**What changes**

- **Colours.** Interface colours move from brown and cream to the logo's palette: Signature Pink, Deep Magenta, Vibrant Orange, Golden Amber, Midnight Black, Warm Ivory and white (P003 §5). The listed values are a proposed baseline (D-125). Each is tested for contrast before use, and derived shades are added where a value fails. Gradients appear only in brand moments, never on cards, tables or controls. Success, warning, error and admission outcomes keep their own semantic colours.
- **Assets.** The asset folders and icon sizes in P003 §4 are produced from the approved TE master (D-017). Vector, light, transparent and single-colour masters do not exist yet (GAP-001); nothing is redrawn or traced, and raster files are never renamed to SVG.
- **Shells.** The attendee portal and scanner shells are layouts only. The scanner shows no camera, validates nothing and has no offline mode (D-012). Demonstration states are labelled.
- **Navigation.** The preview menus are regrouped to P003 §13 and §14. Menus stay data-driven, with stable module ids and room for permission flags. Hiding an item is never authorization.
- **Placements.** Search, notifications, profile and workspace switcher appear only in developer previews, labelled, until they work.
- **Charts.** Chart containers come first, without a chart library. A library is evaluated only when a real chart needs one.

**Unchanged:** the stack, the scope boundaries (P003 §31 matches the plan's Out list), the size budget, the push policy (D-020), and stopping after the completion report for approval.

## Navigation

| Layout | Phone | Tablet | Desktop |
|---|---|---|---|
| Public site | Top bar with a menu | Top bar | Top bar with links |
| Organizer workspace | Bottom bar of five, plus a full menu | Icon rail | Sidebar |
| Owner console | Top bar with a menu | Icon rail | Sidebar, visibly different from the workspace |
| Attendee portal | Bottom bar of five | Tab row | Tab row, one column |
| Scanner | No menu; event, gate, session and connection in the bar | Same | Same |

Hiding a menu item is a convenience. The backend decides what a person may do.

## Testing

- Component tests for behaviour and states.
- Browser tests of the gallery in three browsers, all matrix widths, both themes, with automated accessibility checks.
- By hand: keyboard in real Safari, one screen reader on desktop and one on a phone, 200% text, high-contrast mode.
- First-load JavaScript at or below 150 KB compressed. It is about 123 KB after P02-M11, so each library is measured before it is accepted.

## Acceptance criteria

- **P02-A1** Every component documents its purpose, states, keyboard behaviour and accessible name.
- **P02-A2** RSP-1 to RSP-10 pass for every layout.
- **P02-A3** Applicable accessibility criteria pass. Automated checks alone are not enough.
- **P02-A4** No raw colour outside the token file, enforced by lint.
- **P02-A5** No user-facing text outside the translation files.
- **P02-A6** No dead control, invented figure or unlabelled sample in a normal build.
- **P02-A7** The size budget is met.
- **P02-A8** Phase 01 tests still pass.
- **P02-A9** The TE identity is the only one in use; no checkmark identity remains; missing asset versions are recorded (P003 §32).
- **P02-A10** Five application shells exist as layouts, none presented as working business features (P003 §10).
- **P02-A11** Brand and interface colours meet contrast targets in both themes, and status colours stay semantic rather than decorative (P003 §5).
- **P02-A12** The completion report follows P003 §34, with screenshots stored in `docs/08-quality-assurance/evidence/phase-02/`, and includes a Phase 03 plan.

## Risks

| Risk | Response |
|---|---|
| Artwork arrives late | One logo component and one asset folder to change |
| Library adds too much JavaScript | Measure in M1; reject or load on demand |
| Too many components, unused later | Build only what P03 to P06 need; add others with their feature |
