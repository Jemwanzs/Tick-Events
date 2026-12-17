# Phase 02 completion report

**Status:** Approved 2026-12-17 under option 1 of [section J](#j-outstanding): the manual checks stay open as GAP-032 until the first pilot (D-027). Submitted the same day, in the order of P003 §34. The plan is [PHASE_02_PLAN](PHASE_02_PLAN.md).

## A. Summary

Phase 02 gives Tick'Events its visual identity, a tested set of interface components, and the layouts of all five experiences. All thirteen milestones are built.

**The phase is not marked complete.** One criterion, P02-A3, is only partly met: no one has used the interface with a screen reader, on a real phone, or in real Safari. Every other criterion passes. The decision needed is in [section J](#j-outstanding).

None of this is a business feature. There is no sign-in, event, ticket, payment or scan. The site on Railway, which has no public address yet, shows one page that says it is under development.

### Acceptance criteria

| Criterion | Result | Evidence |
|---|---|---|
| P02-A1 Every component documented | Pass | 54 components in [DESIGN_SYSTEM](../03-brand-and-design/DESIGN_SYSTEM.md); CI fails if one is missing |
| P02-A2 RSP-1 to RSP-10 for every layout | Pass | `layouts.spec.ts` and `reach.spec.ts`; sections E and G |
| P02-A3 Accessibility, beyond automated checks | **Partly met** | Automated checks, keyboard walks and screenshots pass. Screen reader, real phone and real Safari not done |
| P02-A4 No raw colour outside the token file | Pass | `npm run check:colours` |
| P02-A5 No interface text outside the catalogues | Pass | Lint rule, and the pseudo-language test. Two fixed English descriptions remain (GAP-028) |
| P02-A6 No dead control, invented figure or unlabelled sample in a normal build | Pass | Browser tests of the normal build; `check:developer-text` |
| P02-A7 Size budget | Pass | 123.0 KB of 150 KB |
| P02-A8 Phase 01 tests still pass | Pass | Section G |
| P02-A9 Only the TE identity; missing versions recorded | Pass | [BRAND_ASSET_REGISTER](../03-brand-and-design/BRAND_ASSET_REGISTER.md), GAP-001 |
| P02-A10 Five shells, none presented as working | Pass | Section D; previews are labelled and absent from normal builds |
| P02-A11 Contrast in both themes; status colours semantic | Pass | `contrast.test.ts`; ratios in [DESIGN_TOKENS](../03-brand-and-design/DESIGN_TOKENS.md) |
| P02-A12 This report, screenshots and a Phase 03 plan | Pass | Section K; [PHASE_03_PLAN](PHASE_03_PLAN.md) |

## B. Brand identity

- **Logo:** the "TE" monogram with wordmark, approved by the owner (D-017, confirmed in D-235). It is used unchanged, on dark surfaces only. The checkmark identity is not used anywhere.
- **Icons:** browser, Apple, Android and social images are generated from the approved pictures by a script. Nothing is redrawn.
- **Colours:** the logo's palette, with derived shades where a colour failed contrast (approved, D-125 and D-025). The gradient appears only in brand moments.
- **Still missing:** vector files, and versions for light surfaces and in one colour (GAP-001); the SyncScore logo (GAP-002).

## C. Design system

- **Tokens:** colour, type, spacing, shape, shadow and motion, in one file. Light, dark and system themes, remembered on the device.
- **Type:** Outfit, served from our own site.
- **Components:** 54, covering page frame, actions, forms, feedback, registers, dashboards, record details and layouts. What is deferred, and until when, is [listed](../03-brand-and-design/DESIGN_SYSTEM.md#coverage-of-p003-17).
- **Libraries:** Tailwind CSS, React Aria Components, React Hook Form with Valibot, React Intl, Lucide and libphonenumber-js, each approved (D-021, D-122, D-124). No chart, canvas or showcase library.

## D. Application experiences

All are layouts with sample menus, visible only in developer builds.

| Experience | What exists | What does not |
|---|---|---|
| Public site | Header, menu, footer, hero, feature and event cards, proposed homepage | Event pages, search, accounts |
| Organizer workspace | Sidebar, rail and phone bar for 20 modules; page header | Every module |
| Attendee portal | Phone bar and tabs, with the approved menu (D-127) | Tickets, sign-in |
| Scanner | Connection state and labelled demonstration results | Camera, validation, offline admission (D-012) |
| Platform owner console | Dark sidebar with five groups | Every function; staff access |

The Event Design Studio is described, not built: [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md) (D-128 approved).

## E. Responsive checks

- **Sizes:** all nine widths of the [matrix](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md), and 740 × 360 for a phone on its side.
- **Browsers:** Chromium, Firefox and WebKit on a computer. WebKit is Safari's engine, not Safari itself.
- **Result:** no sideways page scrolling, nothing cut off, controls at least 44px high, text 40% longer fits.
- **Text at twice the size:** fits at 320, 768 and 1280px in every layout. This check was new in P02-M13 and found real faults, now fixed (section G).
- **Open:** with doubled text at 320px, labels in the phone bar split inside words (GAP-031).

## F. Accessibility

| Check | Result |
|---|---|
| Automated audit (axe, WCAG 2.2 A and AA rules) on every layout and the gallery, both themes | No violations |
| Keyboard: every stop in every layout and the gallery, at 1280 and 320px | Each is reachable once, visible, uncovered and ringed. Chromium and Firefox; Safari's Tab key skips links by default |
| Dialogs, menus, forms, toasts: focus moves in, stays and returns | Pass, in three browsers |
| Reduced motion | Respected |
| High-contrast mode, imitated in Chromium | Pass after fixes; checked by eye. Not tried in Windows itself |
| Screen reader (NVDA, VoiceOver, TalkBack) | **Not done** |
| Real phones and tablets; real Safari | **Not done** |

No conformance with WCAG is claimed.

## G. Technical and regression checks

Run on 2026-12-17 on the P02-M13 branch, on Windows, unless stated.

| Check | Result |
|---|---|
| Format, lint, types, colour and market checks | Pass |
| Frontend unit tests | 130 passed |
| Rust format and Clippy | Pass |
| Rust tests, with PostgreSQL | 34 passed |
| Release-style web build, size, developer text | Pass; 123.0 KB |
| Browser tests before this branch, in CI (#18) | 468 passed in three browsers |
| New acceptance tests (`reach.spec.ts`) | 66 passed in three browsers, none failed. 24 skipped by design: high contrast is imitated only in Chromium, and WebKit has no full Tab walk |
| Documentation links, licences | Pass |

The full browser suite, both container images and the security scans run in CI on the pull request for this report. They must pass before it can be merged.

**Phase 01 still works:** browser to API to PostgreSQL, health and readiness, outage reporting and the unprivileged database login are covered by the Rust and browser tests above.

**Faults found during the phase, all fixed**

| Found by | Fault |
|---|---|
| Wider checks, P02-M13 | With doubled text, header controls and register cards ran off a 320px screen |
| Wider checks, P02-M13 | In high-contrast mode the logo, chart bars, progress bar, switch and current-page marker lost their meaning |
| WebKit in CI, P02-M11 | Safari left the field being edited behind the save bar |
| WebKit in CI, P02-M7 | A fading button fell below the contrast minimum |
| By eye, P02-M11 | The proposed homepage had no margins and no `main` landmark; long amounts broke inside a group of digits |

**Not a product fault:** the first CI run on `main` for #18 failed because Docker Hub refused a download. The same commit had passed on its pull request. On the rerun, four jobs passed and the browser job stalled while downloading its browsers, before any test ran. So Railway still served #17 when this was written; merging this pull request runs the checks on `main` again and deploys both.

**Performance baseline** for the live home page. Compressed sizes: JavaScript 123.0 KB (about 109 KB at the end of Phase 01, the increase mostly from translation), styles 9 KB, images 39 KB. On a simulated phone (1.6 Mbit/s, 150 ms delay, processor four times slower) the main content appeared after 2.4 and 2.6 seconds, with no layout movement. Those are two readings from five visits; the other three gave no reading, so treat it as a rough baseline.

## H. Documentation

- **New:** this report, [PHASE_03_PLAN](PHASE_03_PLAN.md), [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md), the [prompt register](../10-project-governance/PROMPT_REGISTER.md), ADR 0004.
- **Updated:** brand, design, accessibility, quality and governance documents, the roadmap and the changelog.
- **Decisions:** D-017 to D-026 confirmed; D-109, D-110 and D-121 to D-128 settled; D-129 and D-130 proposed for Phase 03; D-236 open.
- **Traceability:** NFR-RSP, NFR-ACC, NFR-THM, NFR-TOK and NFR-GLB-003 updated with evidence in [REQUIREMENTS_TRACEABILITY](../10-project-governance/REQUIREMENTS_TRACEABILITY.md).

## I. Git and release

| Milestone | Pull request | Commit on `main` |
|---|---|---|
| P02-M1 to M4 | #3, #4, #5, #7 | `215b2e7` (M2), `dbf224d` (M3), `b0f365d` (M4) |
| P02-M5 to M8 | #9, #10, #11, #12 | `98a26d5`, `1436fed`, `9e8d907`, `b64b7a8` |
| P003 records | #14 | `ca2ffad` |
| P02-M9 to M12 | #15, #16, #17, #18 | `0711cdb`, `363c39d`, `75cb29d`, `4210d2b` |
| P02-M13 | This one | – |

- **Pushes:** working branches only, under D-020. Every merge to `main` was made by the owner, or by Claude where the owner allowed it (D-022, D-023).
- **Deployment:** Railway serves the normal web build from `main`, in Amsterdam, after CI passes (D-126). It has no public address, API or database.

## J. Outstanding

**Decision needed to close the phase.** Choose one:

1. **Recommended:** approve the phase with P02-A3 recorded as an open gap (GAP-032). The manual checks are then due before the first pilot, and are repeated on real screens as they are built.
2. Do the manual checks first, and approve afterwards.

| Item | Register | Needed by |
|---|---|---|
| Known defects | None open | – |
| Manual accessibility and device checks | GAP-032 | First pilot |
| Vector, light and single-colour logos | GAP-001 | Print and light surfaces |
| Phone-bar labels with doubled text | GAP-031 | With the real workspace, P05 |
| No searchable list for time zones | GAP-026 | P05 |
| Fixed English page description | GAP-028 | Second language |
| Owner's email address in the public history | GAP-023 | Now |
| Organizer fonts | D-236 | P07 |
| Legal advice on ticket money and data location | D-201, D-203 | Start now |

## K. Screenshots

Sample content only, in [evidence/phase-02](../08-quality-assurance/evidence/phase-02/README.md).

| View | Light | Dark |
|---|---|---|
| Public site, proposed | [Phone](../08-quality-assurance/evidence/phase-02/public-mobile-light.jpg), [desktop](../08-quality-assurance/evidence/phase-02/public-desktop-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-02/public-desktop-dark.jpg) |
| Home page, as deployed | [Phone](../08-quality-assurance/evidence/phase-02/home-live-mobile.jpg) | – |
| Organizer workspace | [Phone](../08-quality-assurance/evidence/phase-02/workspace-mobile-light.jpg), [desktop](../08-quality-assurance/evidence/phase-02/workspace-desktop-light.jpg) | [Desktop](../08-quality-assurance/evidence/phase-02/workspace-desktop-dark.jpg) |
| Owner console | [Desktop](../08-quality-assurance/evidence/phase-02/console-desktop-light.jpg) | – |
| Attendee portal | [Phone](../08-quality-assurance/evidence/phase-02/attendee-mobile-light.jpg) | – |
| Scanner, demonstration result | – | [Phone](../08-quality-assurance/evidence/phase-02/scanner-mobile-dark.jpg) |
| Component gallery | [Dashboard](../08-quality-assurance/evidence/phase-02/gallery-dashboard-light.jpg), [register](../08-quality-assurance/evidence/phase-02/gallery-registers-light.jpg) | [Register](../08-quality-assurance/evidence/phase-02/gallery-registers-dark.jpg) |
| High-contrast mode | [Dashboard](../08-quality-assurance/evidence/phase-02/gallery-high-contrast.jpg) | – |

## L. Next phase

[PHASE_03_PLAN](PHASE_03_PLAN.md): authentication, multi-tenancy, identity and security. It needs your approval, with the decisions it lists. No Phase 03 work has started.
