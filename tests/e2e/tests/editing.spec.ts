import { expect, test, type Page } from '@playwright/test';

import { expectAccessible, expectFits } from '../checks.ts';

async function openEditing(page: Page, width = 1280) {
  await page.setViewportSize({ width, height: 800 });
  await page.goto('/gallery');
  const section = page.getByRole('region', { name: 'Editing a record' });
  await expect(section).toBeVisible();
  return section;
}

test('save waits for a change, then says what happened', async ({ page }) => {
  const section = await openEditing(page);
  const save = section.getByRole('button', { name: 'Save changes' });
  await expect(save).toHaveAttribute('aria-disabled', 'true');
  await expect(save).toHaveAccessibleDescription('Nothing to save');

  await section.getByLabel('Venue').fill('Sample Hall');
  await expect(section.getByRole('status')).toHaveText('You have unsaved changes');
  await save.focus();
  await page.keyboard.press('Enter');
  await expect(section.getByRole('status')).toHaveText('All changes saved');
  // The button stayed, so the keyboard user did too.
  await expect(save).toBeFocused();
});

test('what is typed during a save is still unsaved afterwards', async ({ page }) => {
  const section = await openEditing(page);
  await section.getByLabel('Venue').fill('Sample Hall');
  await section.getByRole('button', { name: 'Save changes' }).click();
  await section.getByLabel('City').fill('Lisbon');
  await page.waitForTimeout(900);
  await expect(section.getByLabel('City')).toHaveValue('Lisbon');
  await expect(section.getByRole('status')).toHaveText('You have unsaved changes');
});

test('a failed save keeps the changes and says so; discard puts back the saved values', async ({
  page,
}) => {
  const section = await openEditing(page);
  await section.getByLabel('Venue').fill('Sample Hall');
  await section.getByLabel('Make the save fail').check();
  await section.getByRole('button', { name: 'Save changes' }).click();
  await expect(section.getByRole('alert')).toContainText('Your changes were not saved');
  await expect(section.getByLabel('Venue')).toHaveValue('Sample Hall');
  await expectAccessible(page);

  await section.getByRole('button', { name: 'Discard changes' }).click();
  await expect(section.getByLabel('Venue')).toHaveValue('Harbour Hall');
  await expect(section.getByRole('alert')).toHaveCount(0);
  await expect(section.getByRole('button', { name: 'Save changes' })).toBeFocused();
});

test('leaving with unsaved changes asks first', async ({ page }) => {
  const section = await openEditing(page);
  await section.getByLabel('Venue').fill('Sample Hall');
  const away = page.getByRole('link', { name: /Attendee/ });
  const dialog = page.getByRole('alertdialog', { name: 'Leave without saving?' });

  await away.click();
  await expect(dialog).toBeVisible();
  await expectAccessible(page);
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toHaveCount(0);
  await expect(section.getByLabel('Venue')).toHaveValue('Sample Hall');

  await away.click();
  await dialog.getByRole('button', { name: 'Leave' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'My tickets' })).toBeVisible();
});

test('with nothing to lose, leaving does not ask', async ({ page }) => {
  await openEditing(page);
  await page.getByRole('link', { name: /Attendee/ }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'My tickets' })).toBeVisible();
});

test('on a phone the save bar stays in view and does not cover the field in use', async ({
  page,
}) => {
  const section = await openEditing(page, 320);
  // City starts behind the bar, where a browser may think it is already in view.
  await section.getByLabel('City').evaluate((field) => {
    window.scrollTo(0, window.scrollY + field.getBoundingClientRect().top - 740);
  });
  await section.getByLabel('City').focus();
  await page.keyboard.type('Lisbon');
  const bar = section.locator('.save-bar');
  await expect(bar).toBeInViewport({ ratio: 1 });
  // Status above, both buttons on one row: no taller than that.
  const [save, discard] = await bar
    .getByRole('button')
    .evaluateAll((buttons) => buttons.map((button) => button.getBoundingClientRect().top));
  expect(save).toBe(discard);
  await expect
    .poll(async () => {
      const field = await section.getByLabel('City').boundingBox();
      const box = await bar.boundingBox();
      if (!field || !box) throw new Error('The field or the bar has no box');
      return box.y - (field.y + field.height);
    })
    .toBeGreaterThanOrEqual(0);
  await expectFits(page);
});

test('steps check one step at a time and keep every answer', async ({ page }) => {
  await page.goto('/gallery');
  const section = page.getByRole('region', { name: 'A form in steps' });
  await expect(section).toContainText('Step 1 of 3');

  // Stopped here, at the field.
  await section.getByRole('button', { name: 'Continue' }).click();
  const series = section.getByLabel('Series title');
  await expect(series).toBeFocused();
  await expect(series).toHaveAccessibleDescription(/Enter the series title/);

  // Enter in a field continues, and focus goes to the new heading.
  await series.fill('Summer evenings');
  await page.keyboard.press('Enter');
  await expect(section.getByRole('heading', { name: 'Choose who can come' })).toBeFocused();
  await expect(section).toContainText('Step 2 of 3');

  await section.getByRole('button', { name: 'Back' }).click();
  await expect(series).toHaveValue('Summer evenings');
  await section.getByRole('button', { name: 'Continue' }).click();
  await section.getByLabel('Audience').selectOption('public');
  await section.getByRole('button', { name: 'Continue' }).click();
  await expect(section.getByRole('heading', { name: 'Check and finish' })).toBeFocused();
  await section.getByRole('checkbox').check();
  await section.getByRole('button', { name: 'Finish' }).click();
  await expect(section).toContainText('All steps are complete');
});
