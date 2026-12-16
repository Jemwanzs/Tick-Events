import { expect, test, type Page } from '@playwright/test';

import { expectAccessible, expectFits, expectTouchTargets } from '../checks.ts';

// Phase 02 acceptance (RSP-1 to RSP-10, A11Y-1 and A11Y-2) for every layout and
// the gallery. layouts.spec.ts covers the other widths, in both themes.
const screens = [
  '/preview/public',
  '/preview/workspace',
  '/preview/console',
  '/preview/attendee',
  '/preview/scanner',
  '/gallery',
] as const;

async function open(page: Page, path: string, width: number, height: number) {
  await page.setViewportSize({ width, height });
  await page.goto(path);
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
}

for (const path of screens) {
  test(`${path} fits the remaining matrix widths and a phone on its side`, async ({ page }) => {
    for (const [width, height] of [
      [360, 740],
      [390, 844],
      [430, 932],
      [740, 360],
      [1024, 768],
      [1440, 900],
    ] as const) {
      await test.step(`${String(width)} x ${String(height)}`, async () => {
        await open(page, path, width, height);
        await expectFits(page);
        await expectTouchTargets(page);
      });
    }
  });

  test(`${path} keeps its layout with text at twice the size`, async ({ page }) => {
    for (const width of [320, 768, 1280]) {
      await test.step(String(width), async () => {
        await open(page, path, width, 800);
        await page.evaluate(() => {
          document.documentElement.style.setProperty('font-size', '200%');
        });
        await expectFits(page);
      });
    }
  });

  for (const [width, height] of [
    [1280, 800],
    [320, 568],
  ] as const) {
    test(`${path} can be walked by keyboard at ${String(width)}px, with focus in sight`, async ({
      page,
      browserName,
    }) => {
      test.skip(browserName === 'webkit', "Safari's Tab key skips links by default");
      test.setTimeout(120_000);
      await open(page, path, width, height);
      const problems: string[] = [];
      const seen = new Set<string>();
      let first = '';
      let last = '';
      for (let step = 0; step < 250; step += 1) {
        await page.keyboard.press('Tab');
        const stop = await page.evaluate(() => {
          const element = document.activeElement;
          if (!(element instanceof HTMLElement) || element === document.body) return null;
          const all = [...document.querySelectorAll('*')];
          const box = element.getBoundingClientRect();
          const style = getComputedStyle(element);
          // Something else drawn over the middle of the control hides its focus.
          const x = Math.min(Math.max(box.left + box.width / 2, 0), innerWidth - 1);
          const y = Math.min(Math.max(box.top + Math.min(box.height / 2, 20), 0), innerHeight - 1);
          const top = document.elementFromPoint(x, y);
          const covered =
            !top || !(element.contains(top) || top.contains(element) || top.closest('label'));
          return {
            id: String(all.indexOf(element)),
            name: `${element.tagName.toLowerCase()} "${(element.getAttribute('aria-label') ?? element.innerText).slice(0, 40)}"`,
            // Date and time fields hold several stops, which the browser marks itself.
            parts: element.matches('input[type="date"], input[type="time"]'),
            outside: box.bottom <= 0 || box.top >= innerHeight || box.width === 0,
            covered,
            ring: style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) >= 2,
          };
        });
        // Past the last control, the browser leaves the page or starts again.
        if (!stop || stop.id === first) break;
        first ||= stop.id;
        if (stop.parts && stop.id === last) continue;
        last = stop.id;
        if (seen.has(stop.id)) problems.push(`${stop.name} was reached twice`);
        seen.add(stop.id);
        if (stop.outside) problems.push(`${stop.name} is out of sight`);
        if (stop.covered) problems.push(`${stop.name} is covered`);
        if (!stop.ring) problems.push(`${stop.name} shows no focus ring`);
        if (problems.length > 5) break;
      }
      expect(problems).toEqual([]);
      expect(seen.size).toBeGreaterThan(2);
      expect(seen.size).toBeLessThan(250);
    });
  }

  test(`${path} passes the audit in high-contrast mode`, async ({ page, browserName }) => {
    test.skip(browserName !== 'chromium', 'Only Chromium can imitate high-contrast mode');
    await page.emulateMedia({ forcedColors: 'active' });
    await open(page, path, 1280, 800);
    await expectFits(page);
    // The audit reads our colours, not the system's that replace them on screen,
    // so its contrast results mean nothing here. Screenshots are checked by eye.
    await expectAccessible(page, ['color-contrast']);
    if (path !== '/gallery') return;

    // Backgrounds are dropped in this mode; these must still be drawn.
    const drawn = (selector: string, pseudo?: string) =>
      page
        .locator(selector)
        .first()
        .evaluate((node, part) => getComputedStyle(node, part).backgroundColor, pseudo);
    const ground = await drawn('body');
    expect(await drawn('.bars-fill')).not.toBe(ground);
    expect(await drawn('.progress-fill')).not.toBe(ground);
    expect(await drawn('.switch:checked')).not.toBe(await drawn('.switch:checked', '::before'));
  });
}
