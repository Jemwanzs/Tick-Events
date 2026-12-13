import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

import { expectAccessible, expectFits, expectTouchTargets } from '../checks.ts';

// The gallery shows every action in every state. It exists only in developer builds.
async function openGallery(page: Page) {
  await page.goto('/gallery');
  await expect(page.getByRole('heading', { name: 'Buttons, links and menus' })).toBeVisible();
}

for (const theme of ['light', 'dark'] as const) {
  test(`actions pass the accessibility audit in ${theme} mode`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: theme });
    await openGallery(page);
    await expectAccessible(page);
    await expectTouchTargets(page);
  });
}

for (const theme of ['light', 'dark'] as const) {
  test(`hovered buttons keep their contrast in ${theme} mode`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: theme });
    await openGallery(page);
    // A faded hover once dropped dark-mode contrast to 4.49:1.
    for (const name of ['Save changes', 'Preview', 'Cancel', 'Delete draft']) {
      const button = page.getByRole('button', { name, exact: true }).first();
      await button.hover();
      const result = await new AxeBuilder({ page })
        .include(
          await button.evaluate((node) => `#${(node.id ||= `hover-${crypto.randomUUID()}`)}`),
        )
        .withRules(['color-contrast'])
        .analyze();
      expect(result.violations, name).toEqual([]);
    }
  });
}

test('actions fit a 320px screen', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await openGallery(page);
  await expectFits(page);
});

test('buttons explain what screen readers need to know', async ({ page }) => {
  await openGallery(page);

  // Icon buttons are named by their label, not their picture.
  for (const name of ['Edit', 'Copy', 'Remove', 'More actions']) {
    const button = page.getByRole('button', { name, exact: true });
    await expect(button).toBeVisible();
    // Square 44px targets. Chromium did not report the overflow when they were wider.
    const box = await button.boundingBox();
    expect(box?.width, name).toBeCloseTo(box?.height ?? 0, 1);
  }

  // Unavailable for a reason: still reachable, and the reason is read with it.
  const publish = page.getByRole('button', { name: 'Publish event' });
  await expect(publish).toHaveAttribute('aria-disabled', 'true');
  await expect(publish).toHaveAccessibleDescription(
    'Add at least one ticket type before publishing.',
  );
  await publish.focus();
  await expect(publish).toBeFocused();

  // Pending: the name changes and presses are ignored.
  await page.getByRole('checkbox', { name: 'Show as pending' }).check();
  const saving = page.getByRole('button', { name: 'Saving…' });
  await expect(saving).toHaveAttribute('aria-disabled', 'true');
  await page.getByRole('checkbox', { name: 'Show as pending' }).uncheck();
  await expect(page.getByRole('button', { name: 'Save changes' }).first()).toBeVisible();

  // A link that opens a new tab says so.
  const external = page.getByRole('link', {
    name: 'Read the WCAG 2.2 guidelines (opens in a new tab)',
  });
  await expect(external).toHaveAttribute('target', '_blank');
  await expect(external).toHaveAttribute('rel', 'noopener noreferrer');
});

test('a menu works by keyboard and returns focus', async ({ page }) => {
  await openGallery(page);
  const trigger = page.getByRole('button', { name: 'Event actions' });
  const status = page.getByRole('status').filter({ hasText: 'Last chosen' });

  await trigger.focus();
  await page.keyboard.press('Enter');
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  await expect(page.getByRole('menuitem', { name: 'Duplicate' })).toBeFocused();
  await expectAccessible(page);

  // The unavailable item is skipped.
  await page.keyboard.press('ArrowDown');
  await expect(page.getByRole('menuitem', { name: 'Rename' })).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await expect(page.getByRole('menuitem', { name: 'Delete event' })).toBeFocused();
  await expect(page.getByRole('menuitem', { name: 'Archive (not available)' })).toHaveAttribute(
    'aria-disabled',
    'true',
  );

  await page.keyboard.press('Enter');
  await expect(menu).toHaveCount(0);
  await expect(status).toHaveText('Last chosen: Delete event');
  await expect(trigger).toBeFocused();

  await page.keyboard.press('Enter');
  await expect(menu).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(menu).toHaveCount(0);
  await expect(trigger).toBeFocused();
  await expect(status).toHaveText('Last chosen: Delete event');
});

test.describe('by touch', () => {
  test.use({ hasTouch: true, viewport: { width: 320, height: 640 } });

  test('a menu opens and chooses with taps', async ({ page }) => {
    await openGallery(page);
    await page.getByRole('button', { name: 'More actions' }).tap();
    await expect(page.getByRole('menu')).toBeVisible();
    await expectFits(page);
    await page.getByRole('menuitem', { name: 'Rename' }).tap();
    await expect(page.getByRole('menu')).toHaveCount(0);
    await expect(page.getByRole('status').filter({ hasText: 'Last chosen' })).toHaveText(
      'Last chosen: Rename',
    );
  });

  test('a pending button ignores taps', async ({ page }) => {
    await openGallery(page);
    await page.getByRole('checkbox', { name: 'Show as pending' }).tap();
    const saving = page.getByRole('button', { name: 'Saving…' });
    // Playwright refuses to tap an aria-disabled control, so tap its position.
    const box = await saving.boundingBox();
    if (!box) throw new Error('The pending button is not on screen');
    await page.touchscreen.tap(box.x + box.width / 2, box.y + box.height / 2);
    await expect(saving).toHaveAttribute('aria-disabled', 'true');
  });
});
