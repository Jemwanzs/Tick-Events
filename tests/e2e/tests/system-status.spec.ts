import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';

const api = new ApiProcess();

test.beforeEach(() => api.start());
test.afterEach(() => api.stop());

async function expectAccessible(page: Page) {
  const result = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
    .analyze();
  expect(result.violations).toEqual([]);
}

test('shows live database values, then a failure after the API stops', async ({ page }) => {
  await page.goto('/system-status');
  const status = page.getByRole('status');
  await expect(status).toHaveText('The API and database are connected.');
  // This value exists only in the database, not in the frontend or the API code.
  await expect(page.getByText('tickevents', { exact: true })).toBeVisible();
  const firstTime = await page.getByRole('time').textContent();

  await page.reload();
  await expect(page.getByRole('time')).not.toHaveText(firstTime ?? '');

  await api.stop();
  await page.reload();
  await expect(status).toHaveText('The API or database could not be reached.');
  await expect(page.getByText('tickevents', { exact: true })).toHaveCount(0);
  await expectAccessible(page);

  await api.start();
  await page.getByRole('button', { name: 'Try again' }).press('Enter');
  await expect(status).toHaveText('The API and database are connected.');
});

for (const colorScheme of ['light', 'dark'] as const) {
  for (const [width, height] of [
    [320, 568],
    [1280, 800],
  ] as const) {
    test(`fits and is accessible at ${String(width)}px in ${colorScheme} mode`, async ({
      page,
    }) => {
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      for (const path of ['/', '/system-status', '/missing']) {
        await page.goto(path);
        await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
        if (path === '/system-status') await expect(page.getByRole('time')).toBeVisible();
        const overflow = await page.evaluate(
          () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
        );
        expect(overflow, `${path} scrolls sideways`).toBe(0);
        await expectAccessible(page);
      }
    });
  }
}
