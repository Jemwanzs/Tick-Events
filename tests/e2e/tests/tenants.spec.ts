import { randomUUID } from 'node:crypto';

import { expect, test, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { setStaffRoles } from '../database.ts';
import { Mailbox } from '../mailbox.ts';
import {
  button,
  expectSound,
  field,
  FIRST,
  heading,
  main,
  newAddress,
  registerAndConfirm,
  registerForWorkspaces,
  signIn,
  turnOnTwoStep,
} from '../people.ts';

const api = new ApiProcess();
const mailbox = new Mailbox();

test.beforeAll(async () => {
  await api.start();
  mailbox.start();
});
test.afterAll(async () => {
  await mailbox.stop();
  await api.stop();
});

/** Someone made a platform owner, signed in again with a code. */
async function platformOwner(page: Page): Promise<string> {
  const email = newAddress();
  await registerAndConfirm(page, mailbox, email);
  const app = await turnOnTwoStep(page);
  await setStaffRoles(email, ['platform_owner']);
  await page.goto('/console/tenants');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Organizers and workspaces')).toBeVisible();
  return email;
}

for (const [width, height] of [
  [320, 568],
  [1280, 800],
] as const) {
  for (const colorScheme of ['light', 'dark'] as const) {
    const look = `at ${String(width)}px in ${colorScheme} mode`;

    test(`staff find a workspace, masked, and see an owner's address only for a reason ${look}`, async ({
      page,
      browser,
    }) => {
      test.setTimeout(150_000);
      // An organizer and their workspace, in a browser of their own.
      const context = await browser.newContext({ colorScheme, viewport: { width, height } });
      const organizer = await context.newPage();
      const owner = newAddress();
      await registerForWorkspaces(organizer, mailbox, owner);
      const name = `Harbour ${randomUUID().slice(0, 8)}`;
      await organizer.goto('/workspaces/new');
      await field(organizer, 'Workspace name').fill(name);
      await button(organizer, 'Create workspace').click();
      await expect(heading(organizer, 'Overview')).toBeVisible();
      // Nothing of the console for them.
      await organizer.goto('/console/tenants');
      await expect(heading(organizer, 'Page not found')).toBeVisible();
      await context.close();

      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const staff = await platformOwner(page);

      // The register finds it by name, with the owner's address masked.
      const search = width < 640 ? await openFilters(page) : main(page);
      await search.getByLabel('Search by workspace or owner').fill(name);
      if (width < 640) await page.getByRole('button', { name: 'Show results' }).click();
      const masked = `${owner.slice(0, 1)}•••@example.org`;
      await expect(main(page).getByText(masked).first()).toBeVisible();
      await expect(main(page).getByText(owner)).toHaveCount(0);
      await expectSound(page);
      await main(page).getByRole('link', { name }).first().click();

      // Organizer 360.
      await expect(heading(page, name)).toBeVisible();
      await expect(main(page).getByText('Draft', { exact: true }).first()).toBeVisible();
      await expectSound(page);
      await section(page, width, 'People and access');
      await expect(main(page).getByText(masked)).toBeVisible();
      await expectSound(page);

      // The full address, for a reason.
      await button(page, 'Show full address').click();
      const dialog = page.getByRole('dialog');
      await dialog.getByRole('button', { name: 'Show address' }).click();
      await expect(dialog.getByText('Say why you need the full address.').first()).toBeVisible();
      await dialog.getByLabel('Reason').fill('The owner asked for help by phone');
      await dialog.getByRole('button', { name: 'Show address' }).click();
      await expect(main(page).getByText(owner)).toBeVisible();
      await expectSound(page);

      // The workspace's activity says who saw it, and why.
      await section(page, width, 'Activity');
      const record = main(page).getByRole('listitem').first();
      await expect(record).toContainText('Amara showed the full address of a workspace owner');
      await expect(record).toContainText('The owner asked for help by phone');
      await expectSound(page);
      await setStaffRoles(staff, []);
    });
  }
}

/** On a phone the filters wait behind a button. */
async function openFilters(page: Page) {
  await page.getByRole('button', { name: 'Filters' }).click();
  return page.getByRole('dialog', { name: 'Filters' });
}

/** Tabs on a wide screen, a list to choose from on a phone. */
async function section(page: Page, width: number, name: string) {
  if (width < 640) {
    await main(page).getByLabel('Sections').selectOption({ label: name });
  } else {
    await main(page).getByRole('tab', { name }).click();
  }
}
