# Development prompt register

**Status:** Current on 2026-12-14.

Each main development prompt from the product owner gets the next sequential reference. Its sections are cited as P00n §n throughout the documents. Requirements taken from a prompt are in [PRODUCT_REQUIREMENTS](../01-product/PRODUCT_REQUIREMENTS.md) and traced in [REQUIREMENTS_TRACEABILITY](REQUIREMENTS_TRACEABILITY.md). Conflicts between prompts are settled in the [decision log](DECISION_LOG.md#conflicts-found-in-source-material).

| Ref | Title | Received | Phase | Status |
|---|---|---|---|---|
| P001 | Project planning and initialization | 2026-12-12 | P00, and the baseline for all phases | Complete: Phase 00 approved (D-015) |
| P002 | Full-stack foundation, brand foundation and deployment preparation | 2026-12-13 | P01 | Complete: Phase 01 approved (D-018) |
| P003 | Brand identity, responsive design system and application experience foundation | 2026-12-14 | P02 | In progress. Extends the approved [Phase 02 plan](../07-development/PHASE_02_PLAN.md) (D-024) |

## P003 section map

P003 asks for Phase 02 to continue under a revised brand direction, with two more application shells and a wider component set. Where it repeats the approved Phase 02 plan, the work already merged stands. The amendment and new milestones are in [PHASE_02_PLAN](../07-development/PHASE_02_PLAN.md#amendment-development-prompt-003).

| § | Subject | Where it is handled | State on 2026-12-14 |
|---|---|---|---|
| 1, 35 | Standing instructions, approved stack | [CLAUDE.md](../../CLAUDE.md), D-001 | Unchanged; no substitution |
| 2 | Review Phase 00 and Phase 01 | [PROJECT_STATUS](PROJECT_STATUS.md) | Both approved; CI green on `main` |
| 3 | Revised brand direction: TE ticket monogram, pink to gold gradient, no checkmark | D-024, D-235; [BRAND_GUIDELINES](../03-brand-and-design/BRAND_GUIDELINES.md) | The approved TE logo (D-017) is the reference (D-235). Interface colours move to the logo's palette in P02-M9 |
| 4 | Brand asset system and icon sizes | P02-M9; [BRAND_ASSET_REGISTER](../03-brand-and-design/BRAND_ASSET_REGISTER.md) | Vector, light, transparent and single-colour masters still missing (GAP-001) |
| 5 | Revised colour system | P02-M9; D-125 | Values are a proposed baseline, subject to contrast tests and owner approval |
| 6 | Central design tokens | [DESIGN_TOKENS](../03-brand-and-design/DESIGN_TOKENS.md); P02-M9 adds missing groups | Mostly built (P02-M2); tenant theme scopes to add |
| 7 | Typography | P02-M2 | Built: Outfit, type scale, tabular figures |
| 8 | Light, dark and system themes | P01, P02-M2 | Built, no flash on load; re-checked with the new palette in P02-M9 |
| 9 | Mobile first, nine widths | [RESPONSIVE_TEST_MATRIX](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md) | Built and tested for each milestone |
| 10 | Five application shells | P02-M7 (public, workspace, console); P02-M10 (attendee, scanner) | Three of five built |
| 11 | Public website foundation | P02-M7; P02-M10 adds hero, feature and event card components | Header built; no public pages yet |
| 12 | Workspace shell: collapsible sidebar, breadcrumbs, header placements | P02-M7; P02-M10 | Sidebar, rail and bottom bar built; collapse and breadcrumbs to add |
| 13 | Organizer navigation groups | P02-M10 | Preview menus follow the earlier grouping; regroup to P003 §13 |
| 14 | Owner console groups | P02-M10 | Preview menu has six items; regroup to P003 §14 |
| 15 | Attendee portal shell | P02-M10 | Not started |
| 16 | Scanner shell | P02-M10 | Not started. No camera, validation or offline admission (D-012) |
| 17 | Component library | P02-M3 to M6; P02-M11 adds what the shells use | Actions, forms, overlays, feedback and registers built |
| 18 | Button hierarchy and states | P02-M3 | Built; "nothing to save" and unsaved-change warning in P02-M11 |
| 19 | Forms and validation | P02-M4 | Built; multi-step and unsaved-change detection in P02-M11 |
| 20 | Data registers | P02-M6 | Built; selection and bulk-action placement in P02-M11 |
| 21 | Analytics cards and chart containers | P02-M11 | Not started. No chart library unless justified |
| 22 | Dialogs and drawers | P02-M5 | Built |
| 23 | Event Design Studio preparation | P02-M12, documentation only | Not started |
| 24 | Accessibility | Every milestone | Automated checks run; manual checks not done |
| 25 | Motion | P02-M2 tokens; reduced motion respected | Built |
| 26 | Performance | `check:size` in CI | 122.4 KB of 150 KB after P02-M8 |
| 27 | Component showcase | Gallery (P02-M1 onward) | Built, developer builds only |
| 28 | Implementation sequence | [PHASE_02_PLAN](../07-development/PHASE_02_PLAN.md#amendment-development-prompt-003) | Mapped to milestones |
| 29 | Automated testing | CI's five required checks | Running on every pull request |
| 30 | Documentation | Every milestone | Ongoing |
| 31 | Scope boundaries | PHASE_02_PLAN scope | Unchanged |
| 32 | Acceptance criteria | P02-A1 to A8, plus P02-A9 to A12 from P003 | Evidenced in P02-M13 |
| 33 | Git and release | D-020, D-117 | Unchanged |
| 34 | Completion report, screenshots, Phase 03 plan | P02-M13 | Not started |
| Preamble | Railway project linked to the repository; custom domains to come | [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project); D-126 | Corrected (D-126): tested web image, Amsterdam, waits for CI. Domain steps ready |
