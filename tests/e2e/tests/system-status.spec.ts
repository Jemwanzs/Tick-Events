import { expect, test } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { expectAccessible } from '../checks.ts';

const api = new ApiProcess();
const connected = 'The API and database are connected.';
const failed = 'The API or database could not be reached.';

test.beforeEach(() => api.start());
test.afterEach(() => api.stop());

test('shows live database values, then a failure after the API stops', async ({ page }) => {
  await page.goto('/system-status');
  const status = page.getByRole('status');
  await expect(status).toHaveText(connected);
  // This value exists only in the database, not in the frontend or the API code.
  await expect(page.getByText('tickevents', { exact: true })).toBeVisible();
  const firstTime = await page.getByRole('time').textContent();

  await page.reload();
  await expect(page.getByRole('time')).not.toHaveText(firstTime ?? '');

  await api.stop();
  await page.reload();
  await expect(status).toHaveText(failed);
  await expect(page.getByText('tickevents', { exact: true })).toHaveCount(0);
  await expectAccessible(page);

  await api.start();
  await page.getByRole('button', { name: 'Try again' }).press('Enter');
  await expect(status).toHaveText(connected);
});

test('tells a database outage from an API outage, and recovers from both', async ({ page }) => {
  // Waits for several of the page's own ten-second checks.
  test.setTimeout(90_000);
  await page.goto('/');
  const status = page.getByRole('status');
  const backend = page.getByRole('listitem').filter({ hasText: 'Backend' });
  const database = page.getByRole('listitem').filter({ hasText: 'Database' });
  await expect(status).toHaveText(connected);
  await expect(backend).toContainText('Connected');
  await expect(database).toContainText('Connected');

  // The page notices by itself. It checks every ten seconds.
  await api.database.cut();
  await expect(status).toHaveText(failed, { timeout: 25_000 });
  await expect(backend).toContainText('Connected');
  await expect(database).toContainText('Unavailable');
  await expect(page.getByText('Reference')).toBeVisible();
  await expectAccessible(page);

  await api.database.open();
  await expect(status).toHaveText(connected, { timeout: 25_000 });

  await api.stop();
  await expect(status).toHaveText(failed, { timeout: 25_000 });
  await expect(backend).toContainText('Unavailable');
  await expect(database).toContainText('Not checked');

  await api.start();
  await page.getByRole('button', { name: 'Try again' }).click();
  await expect(status).toHaveText(connected);
});
