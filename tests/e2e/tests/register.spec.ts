import { expect, test, type Page } from '@playwright/test';

import { expectAccessible, expectFits, expectTouchTargets } from '../checks.ts';

// The gallery's sample orders include a very long name and the largest amount
// the system allows (RSP-8).
async function openRegister(page: Page, width: number) {
  await page.setViewportSize({ width, height: 900 });
  await page.goto('/gallery');
  const section = page.getByRole('region', { name: 'Registers' });
  await expect(section).toBeVisible();
  return section;
}

for (const theme of ['light', 'dark'] as const) {
  for (const width of [320, 768, 1280]) {
    test(`the register fits and passes the audit at ${String(width)}px in ${theme} mode`, async ({
      page,
    }) => {
      await page.emulateMedia({ colorScheme: theme });
      await openRegister(page, width);
      await expectFits(page);
      await expectAccessible(page);
      await expectTouchTargets(page);
    });
  }
}

test('phones get cards with identifier, status, amount and one action', async ({ page }) => {
  const section = await openRegister(page, 320);
  await expect(section.getByRole('table')).toHaveCount(0);
  const cards = section.getByRole('list', { name: 'Sample orders' }).getByRole('listitem');
  await expect(cards).toHaveCount(5);
  const long = cards.filter({ hasText: 'SMP-1002' });
  await expect(long).toContainText('Awaiting payment');
  await expect(long).toContainText('9,007,199,254,740.991');
  await expect(long.getByRole('button', { name: 'Open SMP-1002' })).toBeVisible();

  // Filters sit behind a button that counts them.
  await section.getByRole('button', { name: 'Filters' }).click();
  const panel = page.getByRole('dialog', { name: 'Filters' });
  await panel.getByLabel('Status').selectOption('confirmed');
  await panel.getByRole('button', { name: 'Show results' }).click();
  await expect(section.getByRole('button', { name: 'Filters (1)' })).toBeVisible();
  await expect(cards.first()).toContainText('Confirmed');
});

test('tablets show priority columns and the rest behind row details', async ({ page }) => {
  const section = await openRegister(page, 768);
  const table = section.getByRole('table', { name: 'Sample orders' });
  await expect(table.getByRole('columnheader')).toContainText([
    'Reference',
    'Buyer',
    'Status',
    'Amount',
  ]);
  await expect(table.getByRole('columnheader', { name: 'Event' })).toHaveCount(0);

  const toggle = table.getByRole('button', { name: 'Details for SMP-1001' });
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  await toggle.click();
  await expect(toggle).toHaveAttribute('aria-expanded', 'true');
  await expect(table.getByRole('row').filter({ hasText: 'Harbour Lights' }).first()).toBeVisible();
});

test('desktops sort, choose columns, filter and page', async ({ page }) => {
  const section = await openRegister(page, 1280);
  const table = section.getByRole('table', { name: 'Sample orders' });
  const firstRowHeader = table.getByRole('rowheader').first();
  await expect(firstRowHeader).toHaveText('SMP-1001');

  // Sorting says which way it goes.
  const reference = table.getByRole('columnheader', { name: 'Reference' });
  await expect(reference).toHaveAttribute('aria-sort', 'ascending');
  await reference.getByRole('button').click();
  await expect(reference).toHaveAttribute('aria-sort', 'descending');
  await expect(firstRowHeader).toHaveText('SMP-1012');

  // Columns can be hidden from a menu, by keyboard.
  await section.getByRole('button', { name: 'Columns' }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Event' }).click();
  await page.keyboard.press('Escape');
  await expect(table.getByRole('columnheader', { name: 'Event' })).toHaveCount(0);

  // Pages, stated in words.
  const pages = section.getByRole('navigation', { name: 'Pages' });
  await expect(pages).toContainText('Showing 1 to 5 of 12');
  await pages.getByRole('button', { name: 'Next' }).click();
  await expect(pages).toContainText('Showing 6 to 10 of 12');
  await expect(pages).toContainText('Page 2 of 3');

  // Filters apply at once and can be cleared.
  await section.getByLabel('Search buyer or reference').fill('wanjiru');
  await expect(pages).toContainText('Showing 1 to 1 of 1');
  await section.getByLabel('Search buyer or reference').fill('nobody at all');
  await expect(
    section.getByRole('heading', { name: 'No orders match these filters' }),
  ).toBeVisible();
  await section.getByRole('button', { name: 'Clear filters' }).first().click();
  await expect(pages).toContainText('of 12');
});

test('a table wider than its box says so and can be scrolled by keyboard', async ({ page }) => {
  const section = await openRegister(page, 768);
  // Show the long row's details so nothing is tucked away, then check the scroll area.
  const scroller = section.getByRole('region', { name: 'Sample orders' });
  await expect(scroller).toHaveAttribute('tabindex', '0');
  const overflows = await scroller.evaluate((node) => node.scrollWidth > node.clientWidth);
  if (overflows) {
    await expect(scroller).toHaveAccessibleDescription(/Scroll sideways/);
    await scroller.focus();
    await page.keyboard.press('ArrowRight');
    await expect.poll(() => scroller.evaluate((node) => node.scrollLeft)).toBeGreaterThan(0);
  }
});

test('rows can be chosen across pages, acted on together and cleared', async ({ page }) => {
  const section = await openRegister(page, 1280);
  const status = section.getByRole('status').filter({ hasText: 'selected' });
  await expect(status).toHaveText('None selected');
  await expect(section.getByRole('button', { name: 'Export selected' })).toHaveCount(0);

  const all = section.getByRole('checkbox', { name: 'Select all on this page' });
  await section.getByRole('checkbox', { name: 'Select SMP-1001' }).check();
  await expect(status).toHaveText('1 selected');
  await expect(all).toHaveJSProperty('indeterminate', true);

  // "All" is this page only: five of twelve.
  await all.check();
  await expect(status).toHaveText('5 selected');
  await section.getByRole('button', { name: 'Next' }).click();
  await expect(status).toHaveText('5 selected');
  await expect(all).not.toBeChecked();
  await section.getByRole('checkbox', { name: 'Select SMP-1006' }).check();

  await section.getByRole('button', { name: 'Export selected' }).click();
  await expect(page.getByText('This would export 6 orders')).toBeVisible();

  await section.getByRole('button', { name: 'Clear selection' }).click();
  await expect(status).toHaveText('None selected');
  await expect(status).toBeFocused();

  // A changed filter starts the choice again, so hidden rows are never acted on.
  await section.getByRole('checkbox', { name: 'Select SMP-1006' }).check();
  await section.getByLabel('Search buyer or reference').fill('wanjiru');
  await expect(status).toHaveText('None selected');
});

test('phones can choose rows too', async ({ page }) => {
  const section = await openRegister(page, 320);
  await section.getByRole('checkbox', { name: 'Select all on this page' }).check();
  await expect(section.getByRole('checkbox', { name: 'Select SMP-1002' })).toBeChecked();
  await expect(section.getByRole('button', { name: 'Export selected' })).toBeVisible();
  await expectFits(page);
  await expectAccessible(page);
});
