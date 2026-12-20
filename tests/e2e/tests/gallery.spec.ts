import { expect, test } from '@playwright/test';

import { expectAccessible } from '../checks.ts';

test('the sample dialog works by keyboard and returns focus', async ({ page }) => {
  await page.goto('/gallery');
  const opener = page.getByRole('button', { name: 'Open sample dialog' });
  await opener.focus();
  await page.keyboard.press('Enter');

  const dialog = page.getByRole('dialog', { name: 'Sample dialog' });
  await expect(dialog).toBeVisible();
  const focusInside = () => dialog.evaluate((element) => element.contains(document.activeElement));
  await expect.poll(focusInside).toBe(true);
  await expectAccessible(page);

  // Focus cannot leave the dialog.
  for (let step = 0; step < 3; step += 1) {
    await page.keyboard.press('Tab');
    await expect.poll(focusInside).toBe(true);
  }

  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  await expect(opener).toBeFocused();

  await opener.press('Enter');
  await dialog.getByRole('button', { name: 'Close' }).press('Enter');
  await expect(dialog).toHaveCount(0);
  await expect(opener).toBeFocused();
});

test('the home page does not download the gallery', async ({ page }) => {
  const scripts: string[] = [];
  page.on('request', (request) => {
    if (request.resourceType() === 'script') scripts.push(new URL(request.url()).pathname);
  });
  await page.goto('/');
  await expect(page.getByRole('main').getByRole('listitem')).toHaveCount(3);
  expect(scripts.filter((path) => path.includes('gallery'))).toEqual([]);

  await page.goto('/gallery');
  await expect(page.getByRole('heading', { name: 'Component gallery' })).toBeVisible();
  expect(scripts.filter((path) => path.includes('gallery')).length).toBeGreaterThan(0);
});
