import { randomUUID } from 'node:crypto';

import { expect, test, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { activateWorkspace, setStaffRoles } from '../database.ts';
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

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`staff suspend a workspace for security and lift the suspension at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
    browser,
  }) => {
    test.setTimeout(150_000);
    const context = await browser.newContext({ colorScheme, viewport: { width, height } });
    const organizer = await context.newPage();
    await registerForWorkspaces(organizer, mailbox, newAddress());
    const name = `Summit ${randomUUID().slice(0, 8)}`;
    await organizer.goto('/workspaces/new');
    await field(organizer, 'Workspace name').fill(name);
    await button(organizer, 'Create workspace').click();
    await expect(heading(organizer, 'Overview')).toBeVisible();
    const workspace = new URL(organizer.url()).pathname;
    const id = workspace.split('/').at(-1) ?? '';
    await activateWorkspace(id);

    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);
    await page.goto(`/console/tenants/${id}`);
    await expect(heading(page, name)).toBeVisible();
    await main(page).getByRole('link', { name: 'Suspend workspace' }).click();
    await expect(heading(page, 'Suspend workspace')).toBeVisible();
    await button(page, 'Suspend workspace').click();
    await expect(main(page).getByText('Choose why.').first()).toBeVisible();
    await expectSound(page);
    await main(page)
      .getByRole('radio', { name: /Security/ })
      .check();
    await field(page, 'Reason').fill('The owner reported their account taken over');
    await button(page, 'Suspend workspace').click();
    await expect(toast(page, `${name} is suspended.`)).toBeVisible();
    await expect(heading(page, name)).toBeVisible();
    await expect(main(page).getByText('Suspended for')).toBeVisible();
    await expectSound(page);

    // The organizer's next request finds the workspace closed to them.
    await organizer.goto('/workspaces');
    await expect(
      main(organizer).getByText('This workspace is suspended, so nobody can open it for now.'),
    ).toBeVisible();

    await main(page).getByRole('link', { name: 'Lift suspension' }).click();
    await expect(heading(page, 'Lift suspension')).toBeVisible();
    await field(page, 'Reason').fill('The owner secured their account');
    await button(page, 'Lift suspension').click();
    await expect(toast(page, `${name} is active again.`)).toBeVisible();
    await section(page, width, 'Activity');
    const records = main(page).getByRole('listitem');
    await expect(records.first()).toContainText('Amara lifted the suspension of a workspace');
    await expect(records.nth(1)).toContainText('Amara suspended a workspace');
    await expectSound(page);

    // The workspace opens again, and its history says what Tick'Events did.
    await organizer.goto(`${workspace}/history`);
    const history = main(organizer).getByRole('listitem');
    await expect(history.filter({ hasText: "Tick'Events suspended the workspace" })).toBeVisible();
    await expect(
      history.filter({ hasText: "Tick'Events lifted the suspension of the workspace" }),
    ).toBeVisible();
    await context.close();
    await setStaffRoles(staff, []);
  });
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`staff set up a workspace and its invited owner takes it at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
    browser,
  }) => {
    test.setTimeout(150_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);
    const owner = newAddress();
    const name = `Lakeside ${randomUUID().slice(0, 8)}`;
    await main(page).getByRole('link', { name: 'Set up a workspace' }).click();
    await expect(heading(page, 'Set up a workspace')).toBeVisible();
    await button(page, 'Set up workspace').click();
    await expect(main(page).getByText('Enter a name.').first()).toBeVisible();
    await expectSound(page);
    await field(page, 'Workspace name').fill(name);
    await field(page, "Owner's email address").fill(owner);
    await field(page, 'Reason').fill('Signed up by phone; agreement on file');
    await button(page, 'Set up workspace').click();
    await expect(toast(page, `${name} is set up, and its owner is invited.`)).toBeVisible();
    await expect(heading(page, name)).toBeVisible();
    await expect(
      main(page).getByText('Waiting for its owner to accept the invitation'),
    ).toBeVisible();
    await expectSound(page);
    const id = new URL(page.url()).pathname.split('/').at(-1) ?? '';

    // The owner proves the address with their own account and two-step sign-in.
    const context = await browser.newContext({ colorScheme, viewport: { width, height } });
    const organizer = await context.newPage();
    const link = await mailbox.link(owner, 'invitation');
    await registerForWorkspaces(organizer, mailbox, owner);
    await organizer.goto(link);
    await expect(heading(organizer, `Join ${name}`)).toBeVisible();
    await expectSound(organizer);
    await button(organizer, 'Join workspace').click();
    await expect(heading(organizer, 'Overview')).toBeVisible();
    await expect(organizer).toHaveURL(new RegExp(`/workspaces/${id}$`));
    await organizer.goto(`/workspaces/${id}/invitations`);
    // The status filter holds the same words, hidden.
    const shown = (text: string) => main(organizer).getByText(text).filter({ visible: true });
    await expect(shown('Accepted').first()).toBeVisible();
    // A phone shows fewer columns; a wide screen names who sent it.
    if (width >= 640) await expect(shown("Tick'Events").first()).toBeVisible();
    await expectSound(organizer);
    await organizer.goto(`/workspaces/${id}/history`);
    await expect(
      main(organizer)
        .getByRole('listitem')
        .filter({ hasText: "Tick'Events created the workspace" }),
    ).toBeVisible();
    await context.close();

    await page.reload();
    await expect(heading(page, name)).toBeVisible();
    await expect(
      main(page).getByText('Waiting for its owner to accept the invitation'),
    ).toHaveCount(0);
    await section(page, width, 'Activity');
    await expect(main(page).getByRole('listitem').first()).toContainText(
      'Amara set up a workspace',
    );
    await expectSound(page);
    await setStaffRoles(staff, []);
  });
}

const toast = (page: Page, text: string) =>
  page.getByRole('region', { name: 'Notifications' }).getByText(text);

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
