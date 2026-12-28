import { expect, test, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { addWorkspace, publishTestPlan, setStaffRoles } from '../database.ts';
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

const toast = (page: Page, text: string | RegExp) =>
  page.getByRole('region', { name: 'Notifications' }).getByText(text);

/** Someone made a platform owner, signed in again with a code. */
async function platformOwner(page: Page): Promise<string> {
  const email = newAddress();
  await registerAndConfirm(page, mailbox, email);
  const app = await turnOnTwoStep(page);
  await setStaffRoles(email, ['platform_owner']);
  await page.goto('/console/subscriptions');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Subscriptions')).toBeVisible();
  return email;
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`staff put a workspace on a plan, extend its trial and cancel it, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
  }) => {
    test.setTimeout(180_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);
    await expect(main(page).getByText('Nothing is charged or renewed')).toBeVisible();

    // Each run its own plan and workspace, since earlier runs leave theirs.
    const run = String(Date.now());
    const version = await publishTestPlan(`e2e-sub-${run}`, staff);
    const name = `Subscribed ${run}`;
    const tenant = await addWorkspace(name);
    await page.goto(`/console/subscriptions/${tenant}`);
    await expect(heading(page, `Plan of ${name}`)).toBeVisible();
    await expect(main(page).getByText('No plan is assigned')).toBeVisible();
    await expectSound(page);

    await button(page, 'Put on a plan').click();
    const assigning = page.getByRole('dialog');
    await assigning.getByLabel('Plan version', { exact: true }).selectOption(version);
    await expect(assigning.getByText('It starts with a trial of 14 days.')).toBeVisible();
    await expect(assigning.getByLabel('Currency', { exact: true })).toHaveValue('UGX');
    await assigning.getByLabel('Reason', { exact: true }).fill('Pilot organizer');
    await assigning.getByRole('button', { name: 'Put on this plan' }).click();
    await expect(toast(page, `The plan of ${name} was changed`)).toBeVisible();

    const inForce = main(page).getByRole('region', { name: 'In force now' });
    await expect(inForce.getByText('Trial', { exact: true })).toBeVisible();
    const includes = main(page).getByRole('region', { name: 'What the plan includes' });
    await expect(includes.getByText('Up to 5')).toBeVisible();
    await expect(includes.getByText('Not included').first()).toBeVisible();
    await expectSound(page);

    const every = main(page).getByRole('region', { name: 'Every subscription' });
    await every.getByRole('button', { name: 'Extend the trial' }).click();
    const extending = page.getByRole('dialog');
    await extending.getByLabel('Days to add', { exact: true }).fill('10');
    await extending.getByLabel('Reason', { exact: true }).fill('Late start');
    await extending.getByRole('button', { name: 'Extend the trial' }).click();
    await expect(toast(page, 'The trial of Pilot tier, version 1 was extended')).toBeVisible();

    await every.getByRole('button', { name: 'Cancel' }).click();
    const cancelling = page.getByRole('dialog');
    await cancelling.getByLabel('Reason', { exact: true }).fill('Pilot over');
    await cancelling.getByRole('button', { name: 'Cancel the subscription' }).click();
    await expect(toast(page, 'Pilot tier, version 1 was cancelled')).toBeVisible();
    await expect(main(page).getByText('No plan is assigned')).toBeVisible();
    await expect(every.getByText('Cancelled', { exact: true })).toBeVisible();
    await expectSound(page);

    await setStaffRoles(staff, []);
  });
}
