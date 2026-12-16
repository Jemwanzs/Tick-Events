# Development prompt register

**Status:** Current on 2026-12-14.

Each main development prompt from the product owner gets the next sequential reference. Its sections are cited as P00n §n throughout the documents. Requirements taken from a prompt are in [PRODUCT_REQUIREMENTS](../01-product/PRODUCT_REQUIREMENTS.md) and traced in [REQUIREMENTS_TRACEABILITY](REQUIREMENTS_TRACEABILITY.md). Conflicts between prompts are settled in the [decision log](DECISION_LOG.md#conflicts-found-in-source-material).

| Ref | Title | Received | Phase | Status |
|---|---|---|---|---|
| P001 | Project planning and initialization | 2026-12-12 | P00, and the baseline for all phases | Complete: Phase 00 approved (D-015) |
| P002 | Full-stack foundation, brand foundation and deployment preparation | 2026-12-13 | P01 | Complete: Phase 01 approved (D-018) |
| P003 | Brand identity, responsive design system and application experience foundation | 2026-12-14 | P02 | Built; report awaiting approval. Extends the approved [Phase 02 plan](../07-development/PHASE_02_PLAN.md) (D-024) |

## P003 section map

P003 asks for Phase 02 to continue under a revised brand direction, with two more application shells and a wider component set. Where it repeats the approved Phase 02 plan, the work already merged stands. The amendment and new milestones are in [PHASE_02_PLAN](../07-development/PHASE_02_PLAN.md#amendment-development-prompt-003).

| § | Subject | Where it is handled | State on 2026-12-14 |
|---|---|---|---|
| 1, 35 | Standing instructions, approved stack | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged; no substitution |
| 2 | Review Phase 00 and Phase 01 | [PROJECT_STATUS](PROJECT_STATUS.md) | Both approved; CI green on `main` |
| 3 | Revised brand direction: TE ticket monogram, pink to gold gradient, no checkmark | D-024, D-235; [BRAND_GUIDELINES](../03-brand-and-design/BRAND_GUIDELINES.md) | The approved TE logo (D-017) is the reference (D-235). Interface colours move to the logo's palette in P02-M9 |
| 4 | Brand asset system and icon sizes | P02-M9; [BRAND_ASSET_REGISTER](../03-brand-and-design/BRAND_ASSET_REGISTER.md) | Vector, light, transparent and single-colour masters still missing (GAP-001) |
| 5 | Revised colour system | P02-M9; D-125 | Contrast-tested values approved 2026-12-15 (D-025) |
| 6 | Central design tokens | [DESIGN_TOKENS](../03-brand-and-design/DESIGN_TOKENS.md); P02-M9 adds missing groups | Mostly built (P02-M2); tenant theme scopes to add |
| 7 | Typography | P02-M2 | Built: Outfit, type scale, tabular figures |
| 8 | Light, dark and system themes | P01, P02-M2 | Built, no flash on load; re-checked with the new palette in P02-M9 |
| 9 | Mobile first, nine widths | [RESPONSIVE_TEST_MATRIX](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md) | Built and tested for each milestone |
| 10 | Five application shells | P02-M7 (public, workspace, console); P02-M10 (attendee, scanner) | All five built as layouts, previewed in developer builds |
| 11 | Public website foundation | P02-M7; P02-M11 adds hero, feature and event card components (moved from P02-M10, which covered the shells) | Header, hero, feature and event cards, and footer link areas built; proposed homepage previewed. No public pages yet; social metadata waits for a public address |
| 12 | Workspace shell: collapsible sidebar, breadcrumbs, header placements | P02-M7; P02-M10 | Built: sidebar that collapses to the rail, breadcrumbs, page header with actions area, placements in previews, "Powered by" line |
| 13 | Organizer navigation groups | P02-M10 | Regrouped to §13 with module ids M01 to M20 and permission metadata |
| 14 | Owner console groups | P02-M10 | Regrouped to §14: five groups, 18 items, `X05.*` ids |
| 15 | Attendee portal shell | P02-M10 | Layout built; menu approved (D-127) |
| 16 | Scanner shell | P02-M10 | Layout built with connection state and labelled demonstration results. No camera, validation or offline admission (D-012) |
| 17 | Component library | P02-M3 to M6; P02-M11 adds what the shells use | Built, except what no screen needs yet: [coverage](../03-brand-and-design/DESIGN_SYSTEM.md#coverage-of-p003-17) |
| 18 | Button hierarchy and states | P02-M3 | Built, with "Nothing to save" and the unsaved-change warning |
| 19 | Forms and validation | P02-M4 | Built, with steps and unsaved-change detection |
| 20 | Data registers | P02-M6 | Built, with selection, bulk actions and an error state |
| 21 | Analytics cards and chart containers | P02-M11 | Built: metric cards, chart frame and bar chart, without a chart library |
| 22 | Dialogs and drawers | P02-M5 | Built |
| 23 | Event Design Studio preparation | P02-M12, documentation only | Documented: [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md). Nothing built |
| 24 | Accessibility | Every milestone | Automated checks run; manual checks not done |
| 25 | Motion | P02-M2 tokens; reduced motion respected | Built |
| 26 | Performance | `check:size` in CI | 123.0 KB of 150 KB; baseline in the [report](../07-development/PHASE_02_REPORT.md#g-technical-and-regression-checks) |
| 27 | Component showcase | Gallery (P02-M1 onward) | Built, developer builds only |
| 28 | Implementation sequence | [PHASE_02_PLAN](../07-development/PHASE_02_PLAN.md#amendment-development-prompt-003) | Mapped to milestones |
| 29 | Automated testing | CI's five required checks | Running on every pull request |
| 30 | Documentation | Every milestone | Ongoing |
| 31 | Scope boundaries | PHASE_02_PLAN scope | Unchanged |
| 32 | Acceptance criteria | P02-A1 to A8, plus P02-A9 to A12 from P003 | Evidenced in the [report](../07-development/PHASE_02_REPORT.md#acceptance-criteria); P02-A3 partly met |
| 33 | Git and release | D-020, D-117 | Unchanged |
| 34 | Completion report, screenshots, Phase 03 plan | P02-M13 | Not started |
| Preamble | Railway project linked to the repository; custom domains to come | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project); D-126 | Corrected (D-126): tested web image, Amsterdam, waits for CI. Domain steps ready |
