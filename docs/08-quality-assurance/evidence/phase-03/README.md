# Phase 03 screenshots

**Status:** Taken 2026-12-24 on the P03-M8 branch, in Chromium on Windows, by [`tests/e2e/evidence/phase-03.spec.ts`](../../../../tests/e2e/evidence/phase-03.spec.ts). Used by the [completion report](../../../07-development/PHASE_03_REPORT.md#j-screenshots).

Every person, address and workspace is invented, and times are in UTC. The pages come from a developer build with the account pages turned on; the live site has none of them.

Each picture is the whole page. On a phone the workspace menu bar is fixed to the bottom of the screen; in a whole-page picture taller than the screen it shows where the first screen ends, over the content there, as on `member-access-mobile-light.jpg`. That is how whole-page pictures draw fixed bars, not how the page looks on a phone.

Never taken: the page that shows an authenticator key and its QR code, and the page that shows recovery codes (P004 §47 J). The two-step pictures show the start and the end only.

To take them again: `npm run test:e2e -- --config=playwright.evidence.config.ts`. It needs the database, as every browser test does, and replaces the files here.
