import { expect, test, type Page } from '@playwright/test';

import { expectAccessible, expectFits, expectTouchTargets } from '../checks.ts';

// The pseudo-language (shared/i18n/pseudo.ts) makes every message at least 40%
// longer, with accents and brackets. Layouts must still fit, and text that
// skipped the catalogue shows up without brackets. Developer builds only.
const pages = [
  '/',
  '/gallery',
  '/create-account',
  '/sign-in',
  '/reset-password',
  '/preview/public',
  '/preview/workspace',
  '/preview/console',
  '/preview/attendee',
  '/preview/scanner',
] as const;

async function open(page: Page, path: string, width: number) {
  await page.setViewportSize({ width, height: 800 });
  await page.goto(`${path}?locale=en-XA`);
  await expect(page.locator('html')).toHaveAttribute('lang', 'en-XA');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(/^\[.+\]$/);
}

for (const path of pages) {
  for (const width of [320, 768, 1280]) {
    test(`${path} fits with longer text at ${String(width)}px`, async ({ page }) => {
      await open(page, path, width);
      await expectFits(page);
      await expectTouchTargets(page);
      await expectAccessible(page);
    });
  }

  test(`${path} takes every heading, button and label from the catalogue`, async ({ page }) => {
    await open(page, path, 1280);
    // Sample content (buyer names, order references in row headers) is data, not interface text.
    const names = await page
      .locator('h1, h2, h3, button, label, legend, thead th, [aria-label]')
      .evaluateAll((elements) =>
        elements
          .filter((element) => !element.closest('[hidden], .visually-hidden'))
          .map((element) => element.getAttribute('aria-label') ?? element.textContent.trim())
          .filter((name) => /[A-Za-z]/.test(name)),
      );
    expect(names.length).toBeGreaterThan(0);
    expect(names.filter((name) => !name.includes('['))).toEqual([]);
  });
}

test('a normal build has no pseudo-language', async ({ page }) => {
  await page.goto('http://127.0.0.1:4174/?locale=en-XA');
  await expect(page.locator('html')).toHaveAttribute('lang', /^en(-[A-Z]{2})?$/);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Great experiences start here.');
});
