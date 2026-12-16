# Accessibility

**Status:** WCAG 2.2 AA target Approved (P001 §7). Criteria below are Proposed. No conformance is claimed; that requires an audit of built software. Automated and keyboard checks run on every layout; no screen reader or real device has been used yet (GAP-032).

## Standard

WCAG 2.2, levels A and AA, for every experience including the scanner and generated passes.

## Acceptance criteria

| ID | Criterion |
|---|---|
| A11Y-1 | Every function works with a keyboard, in a logical order, with no traps |
| A11Y-2 | Focus is always visible and not hidden behind sticky elements |
| A11Y-3 | Text, icons and controls meet the contrast limits in [DESIGN_TOKENS](DESIGN_TOKENS.md) in both themes |
| A11Y-4 | Colour is never the only signal |
| A11Y-5 | Every input has a visible label, and errors are linked to their field and announced |
| A11Y-6 | Pages have landmarks, one main heading and a skip link |
| A11Y-7 | Dialogs trap focus, close with Escape and return focus |
| A11Y-8 | Dynamic results such as payment or scan status are announced |
| A11Y-9 | Dragging always has a simple alternative |
| A11Y-10 | Time limits, such as ticket holds, warn the user and can be extended where stock rules allow |
| A11Y-11 | Login does not depend on memory or puzzles; paste and password managers work |
| A11Y-12 | Users do not have to enter the same information twice in one process |
| A11Y-13 | Reduced-motion settings are honoured |
| A11Y-14 | Page language is set, and changes of language are marked |

## Product-specific needs

- **Scanner:** results use large text, an icon, colour and distinct sounds. Vibration is an extra, because iOS Safari does not support the Vibration API. Screen-reader announcements must be short enough for continuous scanning.
- **Pass:** the pass page shows the same details as text next to the QR image. The manual code can be read and copied.
- **Checkout:** the hold timer is announced at useful points, not every second.
- **Organizer content:** the editor asks for banner alternative text and checks colours.
- **Design Studio:** positions can be set with fields as well as by dragging.

## Verification

1. Automated checks in component and end-to-end tests. These find only some problems.
2. An automated keyboard walk, doubled text and high-contrast check for every layout (`reach.spec.ts`), and a manual keyboard pass for every new screen.
3. A screen-reader pass for critical journeys: NVDA with Firefox or Chrome, VoiceOver on iOS, TalkBack on Android.
4. An independent audit before commercial launch (Proposed, Phase 13).
