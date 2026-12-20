import { expect, test, type Locator, type Page } from '@playwright/test';

import { expectAccessible, expectFits } from '../checks.ts';

async function openGallery(page: Page) {
  await page.goto('/gallery');
  await expect(page.getByRole('heading', { name: 'Dialogs and side panels' })).toBeVisible();
}

const focusInside = (element: Locator) => () =>
  element.evaluate((node) => node.contains(document.activeElement));

test('a confirmation starts on Cancel, ignores outside clicks and reports the result', async ({
  page,
}) => {
  await openGallery(page);
  const opener = page.getByRole('button', { name: 'Delete a sample draft' });
  // By keyboard: Safari does not focus a clicked button, so it has nothing to return to.
  await opener.focus();
  await page.keyboard.press('Enter');

  const dialog = page.getByRole('alertdialog', { name: 'Delete this draft?' });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
  await expectAccessible(page);

  // A click on the backdrop neither dismisses a confirmation nor takes focus out of it.
  await page.mouse.click(5, 5);
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();

  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  await expect(opener).toBeFocused();

  await page.keyboard.press('Enter');
  await dialog.getByRole('button', { name: 'Delete draft' }).click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole('status').filter({ hasText: 'Sample draft deleted' })).toBeVisible();
});

test('a side panel keeps focus inside and gives it back', async ({ page }) => {
  await openGallery(page);
  const opener = page.getByRole('button', { name: 'Open side panel' });
  await opener.focus();
  await page.keyboard.press('Enter');

  const panel = page.getByRole('dialog', { name: 'Sample side panel' });
  await expect(panel).toBeVisible();
  await expect.poll(focusInside(panel)).toBe(true);
  for (let step = 0; step < 3; step += 1) {
    await page.keyboard.press('Tab');
    await expect.poll(focusInside(panel)).toBe(true);
  }
  await panel.getByRole('button', { name: 'Close' }).click();
  await expect(panel).toHaveCount(0);
  await expect(opener).toBeFocused();
});

test('toasts are announced, can be dismissed and leave on their own', async ({ page }) => {
  await page.clock.install();
  await openGallery(page);
  const region = page.getByRole('region', { name: 'Notifications' });

  await page.getByRole('button', { name: 'Show a confirmation' }).click();
  const polite = region.locator('[aria-live="polite"]');
  await expect(polite).toContainText('Sample draft saved.');

  await page.getByRole('button', { name: 'Show an error' }).click();
  const assertive = region.locator('[aria-live="assertive"]');
  await expect(assertive).toContainText('The sample could not be saved.');
  // The pointer holds toasts open, however long the audit takes.
  await assertive.getByRole('listitem').hover();
  await expectAccessible(page);

  await assertive.getByRole('button', { name: 'Dismiss' }).click();
  await expect(assertive.getByRole('listitem')).toHaveCount(0);

  // Move the pointer away, or the toast is held open.
  await page.mouse.move(0, 0);
  await page.clock.runFor(8_000);
  await expect(polite.getByRole('listitem')).toHaveCount(0);
});

test('progress is stated in words', async ({ page }) => {
  await openGallery(page);
  const bar = page.getByRole('progressbar', { name: 'Importing attendees' });
  await expect(bar).toHaveAttribute('aria-valuetext', '30%');
  await page.getByRole('button', { name: 'Advance by 10%' }).click();
  await expect(bar).toHaveAttribute('aria-valuetext', '40%');
});

for (const theme of ['light', 'dark'] as const) {
  test(`on a 320px phone a dialog fills the screen (${theme} mode)`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: theme });
    await page.setViewportSize({ width: 320, height: 640 });
    await openGallery(page);
    await expectAccessible(page);
    await expectFits(page);

    await page.getByRole('button', { name: 'Open sample dialog' }).click();
    const dialog = page.getByRole('dialog', { name: 'Sample dialog' });
    await expect(dialog).toBeVisible();
    // Audit after the fade-in, not halfway through it.
    await expect(page.locator('.modal')).not.toHaveAttribute('data-entering');
    const box = await dialog.boundingBox();
    expect(box?.width).toBeCloseTo(320, 0);
    await expectAccessible(page);
  });
}
