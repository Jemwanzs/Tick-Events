import { expect, test, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { letConfirmationLapse } from '../database.ts';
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
  signIn,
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

const toast = (page: Page, text: string) =>
  page.getByRole('region', { name: 'Notifications' }).getByText(text);

/** Creates a workspace and stays in it. Returns its address. */
async function createWorkspace(page: Page, name: string): Promise<string> {
  await page.goto('/workspaces/new');
  await field(page, 'Workspace name').fill(name);
  await button(page, 'Create workspace').click();
  await expect(heading(page, 'Overview')).toBeVisible();
  return new URL(page.url()).pathname;
}

async function invite(page: Page, workspace: string, email: string) {
  await page.goto(`${workspace}/invitations/new`);
  await field(page, 'Email address').fill(email);
  await main(page).getByRole('checkbox', { name: 'Support' }).check();
  await button(page, 'Send invitation').click();
}

for (const [width, height] of [
  [320, 568],
  [1280, 800],
] as const) {
  for (const colorScheme of ['light', 'dark'] as const) {
    const look = `at ${String(width)}px in ${colorScheme} mode`;

    test(`a workspace is created and someone new joins it ${look}`, async ({ page, browser }) => {
      test.setTimeout(120_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const email = newAddress();
      const guest = newAddress();
      await registerAndConfirm(page, mailbox, email);

      await page.goto('/workspaces');
      await expect(main(page).getByText('You have no workspace yet')).toBeVisible();
      await expectSound(page);
      await main(page).getByRole('link', { name: 'Create a workspace' }).click();
      await expect(heading(page, 'Create a workspace')).toBeVisible();
      await expectSound(page);
      const workspace = await createWorkspace(page, 'Harbour Lights');
      await expectSound(page);

      // Inviting asks for the password when it was last given long ago.
      await letConfirmationLapse(email);
      await page.goto(`${workspace}/invitations/new`);
      await expect(main(page).getByRole('checkbox', { name: 'Support' })).toBeVisible();
      await expect(main(page).getByRole('checkbox', { name: 'Owner' })).toHaveCount(0);
      await expectSound(page);
      await invite(page, workspace, guest);
      const identity = page.getByRole('dialog', { name: 'Confirm that it is you' });
      await identity.getByLabel('Current password', { exact: true }).fill(FIRST);
      await identity.getByRole('button', { name: 'Confirm' }).click();
      await expect(heading(page, 'Invitations')).toBeVisible();
      await expect(main(page).getByText(guest).first()).toBeVisible();
      await expectSound(page);

      // The link says which address to use, and nobody joins by opening it.
      const context = await browser.newContext({ colorScheme, viewport: { width, height } });
      const other = await context.newPage();
      await other.goto(await mailbox.link(guest, 'invitation'));
      await expect(heading(other, 'Join Harbour Lights')).toBeVisible();
      await expect(other).toHaveURL(/\/invitation$/);
      await expect(main(other).getByText(guest).first()).toBeVisible();
      await expectSound(other);
      const link = await mailbox.link(guest, 'invitation');
      await registerAndConfirm(other, mailbox, guest);
      await other.goto(link);
      await expectSound(other);
      await button(other, 'Join workspace').click();
      await expect(heading(other, 'Overview')).toBeVisible();
      await expect(other).toHaveURL(new RegExp(`${workspace}$`));
      await expect(main(other).getByText('Support')).toBeVisible();
      // It works once.
      await other.goto('/workspaces');
      await other.goto(link);
      await expect(heading(other, 'This invitation does not work')).toBeVisible();
      await expectSound(other);
      await context.close();
    });
  }

  test(`a member is suspended, restored and removed at ${String(width)}px`, async ({
    page,
    browser,
  }) => {
    test.setTimeout(120_000);
    await page.setViewportSize({ width, height });
    const guest = newAddress();
    await registerAndConfirm(page, mailbox, newAddress());
    const workspace = await createWorkspace(page, 'Night Market');
    await invite(page, workspace, guest);
    await expect(heading(page, 'Invitations')).toBeVisible();

    const context = await browser.newContext();
    const other = await context.newPage();
    await registerAndConfirm(other, mailbox, guest);
    await other.goto(await mailbox.link(guest, 'invitation'));
    await button(other, 'Join workspace').click();
    await expect(heading(other, 'Overview')).toBeVisible();
    // Support may not see who else is here, whatever address they type.
    await other.goto(`${workspace}/people`);
    await expect(main(other).getByText(guest)).toHaveCount(0);

    await page.goto(`${workspace}/people`);
    // Both are called Amara; nothing can be done about oneself.
    const actions = main(page).getByRole('button', { name: 'Actions for Amara' });
    await expect(actions).toHaveCount(1);
    await expectSound(page);
    const carryOut = async (action: string) => {
      await actions.click();
      await page.getByRole('menuitem', { name: action }).click();
      const question = page.getByRole('alertdialog');
      await expect(question.getByRole('button', { name: 'Cancel' })).toBeFocused();
      await expectSound(page);
      await question.getByRole('button', { name: action }).click();
    };
    await carryOut('Suspend');
    await expect(toast(page, 'Amara is suspended.')).toBeVisible();
    await other.goto(workspace);
    await expect(heading(other, 'You cannot open this workspace')).toBeVisible();
    await expectSound(other);
    await carryOut('Restore');
    await expect(toast(page, 'Amara is restored.')).toBeVisible();
    await other.goto(workspace);
    await expect(heading(other, 'Overview')).toBeVisible();
    await carryOut('Remove');
    await expect(toast(page, 'Amara is removed.')).toBeVisible();
    await expect(actions).toHaveCount(0);
    await other.goto('/workspaces');
    await expect(main(other).getByText('You have no workspace yet')).toBeVisible();
    await context.close();
  });
}

test('two workspaces stay apart in two tabs, and in one', async ({ page, context }) => {
  await registerAndConfirm(page, mailbox, newAddress());
  const guest = newAddress();
  const first = await createWorkspace(page, 'Harbour Lights');
  await invite(page, first, guest);
  await expect(main(page).getByText(guest).first()).toBeVisible();
  const second = await createWorkspace(page, 'Night Market');

  const tab = await context.newPage();
  await tab.goto(`${first}/invitations`);
  await expect(main(tab).getByText(guest).first()).toBeVisible();

  // The other tab changes nothing here, also after a reload.
  await expect(page.getByRole('banner')).toContainText('Night Market');
  await page.goto(`${second}/invitations`);
  await expect(main(page).getByText('No invitations')).toBeVisible();
  await expect(main(page).getByText(guest)).toHaveCount(0);
  await expect(tab.getByRole('banner')).toContainText('Harbour Lights');

  // By keyboard, through the menu in the header.
  await tab.getByRole('button', { name: 'Change workspace' }).focus();
  await tab.keyboard.press('Enter');
  await expect(tab.getByRole('menuitem', { name: 'Night Market' })).toBeFocused();
  await tab.keyboard.press('Enter');
  await expect(tab.getByRole('banner')).toContainText('Night Market');
  await expect(tab.getByText('Harbour Lights')).toHaveCount(0);
  await expect(main(tab)).toBeFocused();
});

test('someone else cannot open a workspace, nor learn that it exists', async ({
  page,
  browser,
}) => {
  await registerAndConfirm(page, mailbox, newAddress());
  const workspace = await createWorkspace(page, 'Harbour Lights');

  const context = await browser.newContext();
  const other = await context.newPage();
  const email = newAddress();
  await registerAndConfirm(other, mailbox, email);
  await other.goto(`${workspace}/people`);
  await expect(heading(other, 'You cannot open this workspace')).toBeVisible();
  await expect(other.getByText('Harbour Lights')).toHaveCount(0);
  const answer = await other.request.get(`/api/v1${workspace}`);
  const invented = await other.request.get(
    '/api/v1/workspaces/00000000-0000-7000-8000-000000000000',
  );
  expect([answer.status(), invented.status()]).toEqual([404, 404]);

  // Signed out, the address asks to sign in first and then says the same.
  await context.clearCookies();
  await other.goto(`${workspace}/people`);
  await signIn(other, email, FIRST);
  await expect(heading(other, 'You cannot open this workspace')).toBeVisible();
  await context.close();
});
