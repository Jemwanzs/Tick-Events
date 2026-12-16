import { expect, test } from '@playwright/test';

import { expectAccessible, expectFits } from '../checks.ts';

test('a chart gives the same figures as a table', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 800 });
  await page.goto('/gallery');
  const chart = page.getByRole('figure', { name: 'Tickets sold by type' });
  await expect(chart).toContainText('Standard tickets sold the most: 412 of 758');
  await chart.getByText('Show as a table').click();
  const table = chart.getByRole('table', { name: 'Tickets sold by type' });
  await expect(table.getByRole('row')).toHaveCount(5);
  await expect(table.getByRole('row', { name: /Standard/ })).toContainText('412');
  await expectFits(page);
  await expectAccessible(page);

  // The bars start at zero: an empty type has no bar, the largest fills its track.
  const widths = await chart
    .locator('.bars-fill')
    .evaluateAll((bars) =>
      bars.map(
        (bar) =>
          bar.getBoundingClientRect().width /
          (bar.parentElement?.getBoundingClientRect().width ?? 1),
      ),
    );
  expect(widths[0]).toBeCloseTo(1, 2);
  expect(widths[1]).toBeCloseTo(250 / 412, 2);
  expect(widths[3]).toBe(0);
});

test('tabs work by arrow key on a desktop and become a select on a phone', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/gallery');
  const section = page.getByRole('region', { name: 'Tabs and record details' });
  await expect(section).toContainText('Not provided');
  await section.getByRole('tab', { name: 'Details' }).focus();
  await page.keyboard.press('ArrowRight');
  await expect(section.getByRole('tab', { name: 'Notes' })).toHaveAttribute(
    'aria-selected',
    'true',
  );
  await expect(section.getByRole('tabpanel')).toContainText('Sample notes');

  // The same section stays open when the screen turns or narrows.
  await page.setViewportSize({ width: 320, height: 800 });
  const select = section.getByRole('combobox', { name: 'Record sections' });
  await expect(select).toHaveValue('notes');
  await select.selectOption('activity');
  await expect(section).toContainText('Sample activity');
  await expectFits(page);
  await expectAccessible(page);
});
