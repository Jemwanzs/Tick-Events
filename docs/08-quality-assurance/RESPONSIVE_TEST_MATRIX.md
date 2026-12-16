# Responsive test matrix

**Status:** Widths Approved (P001 §7). Heights, devices and procedure Proposed. Criteria RSP-1 to RSP-10 are in [RESPONSIVE_DESIGN](../03-brand-and-design/RESPONSIVE_DESIGN.md#acceptance-criteria).

These widths are samples, not breakpoints. Between them, resize slowly and watch for breaks.

| Width | Height | Represents | Automated | Manual |
|---:|---:|---|---|---|
| 320 | 568 | Smallest phone; desktop at 400% zoom | Every screen | Critical journeys |
| 360 | 740 | Common Android size | Every screen | Critical journeys |
| 390 | 844 | Standard iPhone size | Every screen | Critical journeys |
| 430 | 932 | Large phone | Critical | Spot check |
| 768 | 1024 | Tablet portrait | Every screen | Critical journeys |
| 1024 | 768 | Tablet landscape, small laptop | Every screen | Spot check |
| 1280 | 800 | Laptop | Every screen | Critical journeys |
| 1440 | 900 | Desktop | Critical | Spot check |
| 1920 | 1080 | Large monitor | Critical | Spot check |

Also test landscape phones at 740 × 360 for checkout, the pass and the scanner.

## Each screen

| Check | Light | Dark |
|---|---|---|
| No page-level horizontal scroll (automated) | ☐ | ☐ |
| No clipping or overlap | ☐ | ☐ |
| Main task by touch | ☐ | ☐ |
| Main task by keyboard | ☐ | ☐ |
| Long text and large amounts | ☐ | ☐ |
| Loading, empty and error states | ☐ | ☐ |
| On-screen keyboard does not cover the field | ☐ | ☐ |

## Browsers

| Browser | Support (Proposed) |
|---|---|
| Chrome on Android, Safari on iOS | Current and previous two major versions |
| Chrome, Edge, Firefox, Safari on desktop | Current and previous version |
| Samsung Internet | Current version |
| In-app browsers such as WhatsApp and Instagram | Event page and checkout |

Safari's Tab key skips links by default, on every site; Option+Tab reaches them. The automated WebKit test therefore focuses links directly. Check the full Tab order by hand in real Safari.

In-app browsers matter because event links are often shared in chats, and they sometimes block payment redirects or downloads.

## Physical devices

Needed before P10 (DEP-008): a low-cost Android phone, a mid-range Android phone, a recent iPhone, an older supported iPhone, and one tablet. Confirm popular models with pilot organizers.

## Results log

| Date | Commit | Screen | Widths | Theme | Tester | Result | Defects |
|---|---|---|---|---|---|---|---|
| 2026-12-17 | P02-M13 branch | Five layout previews and gallery: remaining widths, phone on its side, doubled text, full keyboard walk, high-contrast mode | 320, 360, 390, 430, 740 × 360, 768, 1024, 1280, 1440 | Light; high contrast | Automated (`reach.spec.ts`): 66 passed, 24 skipped by design, in three browsers. Screenshots by eye | Pass after fixes | Fixed: header controls, register cards and status badges overflowed with doubled text at 320; logo, bars, progress, switch and current page lost their meaning in high contrast. Open: GAP-031 |
| 2026-12-16 | P02-M11 branch | Gallery with editing forms, steps, row selection, metrics, chart and tabs; proposed public homepage; also in the pseudo-language | 320, 768, 960, 1280, 1920 | Light and dark | Automated: Chromium (156 tests). Firefox and WebKit run in CI | Pass: 155 in the full run; one failed because the test clicked outside the visible page, and passed when rerun after the test was corrected. No overflow, no axe violations, 44 px targets. Phone, tablet and desktop screenshots checked by eye | Found by eye and fixed before commit: proposed homepage without margins or a `main` landmark (now tested); menu on two rows at 960; amounts breaking inside a group of digits; save bar three rows tall at 320. Found by WebKit in CI: Safari left a focused field behind the save bar; the form now scrolls it clear, tested in all three engines |
| 2026-12-15 | P02-M10 branch | Five layout previews: public, workspace (sidebar open and collapsed), console, attendee portal, scanner with each demonstration result; also in the pseudo-language | 320, 768, 1280, 1920 | Light and dark | Automated: Chromium (143 tests). Firefox and WebKit run in CI | Pass: no overflow, no axe violations, 44 px targets; collapse remembered after reload; breadcrumbs; placements contain no controls; scanner connection follows the browser and never shows admit offline. Phone, tablet and desktop screenshots checked by eye | "Dashboard" broke mid-word in the phone bar (found by eye, present since P02-M7); fixed with a smaller bar label |
| 2026-12-14 | P02-M9 branch | Every existing browser test after the move to the TE palette: home, gallery, layout previews, register, forms, dialogs, actions, pseudo-language | 320 to 1920, as each test sets | Light and dark | Automated: Chromium (115 tests). Firefox and WebKit run in CI | Pass: no axe violations, including colour contrast; icons and manifest served. Screenshots of home, workspace and gallery checked by eye in both themes | None open |
| 2026-12-14 | P02-M8 branch | Home, gallery and the three layout previews in the pseudo-language (text at least 40% longer) | 320, 768, 1280 | Light | Automated: Chromium, Firefox and WebKit | Pass: no overflow, no axe violations, controls at least 44 px high; every heading, button and label from the catalogue | None open |
| 2026-12-13 | P02-M7 branch | Layout previews: public site, organizer workspace, owner console | 320, 768, 1280, 1920 | Both | Automated: Chromium, Firefox and WebKit | Pass: no overflow, no axe violations, controls and menu links at least 44 px high; bottom bar, rail and sidebar each at their width; keyboard and touch navigation | None open |
| 2026-12-13 | P02-M6 branch | Gallery register: long names, the largest amount, 0, 2 and 3 decimal currencies | 320, 768, 1280 | Both | Automated: Chromium, Firefox and WebKit | Pass (RSP-8): cards at 320, priority columns with details at 768, full table at 1280; sideways scrolling only inside the labelled, focusable table area; no axe violations; controls at least 44 px high | None open |
| 2026-12-13 | P002 branch | Foundation home, system status, not found | All nine widths, and 740 × 360 | Both | Automated: Chromium, Firefox and WebKit | Pass: no overflow, no clipping, no axe violations, controls at least 44 px high. 200% text fits at 320 | None open |
| 2026-12-13 | P002 branch | Foundation home, system status | 320, 390, 768, 1280 | Mixed | By eye, screenshots | Pass | None open |
| 2026-12-12 | Phase 01 branch | Home, system status, not found (developer skeleton) | 320, 1280 | Both | Automated, Chromium | Pass: no overflow, no axe violations | None open |
