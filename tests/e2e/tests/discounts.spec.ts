import { expect, test, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { addWorkspace, setStaffRoles } from '../database.ts';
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
  await page.goto('/console/discounts');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Discounts')).toBeVisible();
  return email;
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`staff ask a second person for a discount for one workspace, and take the request back, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
  }) => {
    test.setTimeout(180_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);
    await expect(main(page).getByText('Every discount needs a second person')).toBeVisible();
    await expectSound(page);

    // Each run its own discount and workspace, since earlier runs leave theirs.
    const run = String(Date.now());
    const reference = `E2E-${run}`;
    const name = `Discounted ${run}`;
    await addWorkspace(name);

    await button(page, 'Ask for a discount').click();
    const asking = page.getByRole('dialog');
    await asking.getByRole('button', { name: 'Ask a second person' }).click();
    await expect(asking.getByText('Give the discount a reference.')).toBeVisible();
    await asking.getByLabel('Reference', { exact: true }).fill(reference.toLowerCase());
    await asking.getByLabel('Description', { exact: true }).fill('A discount for a browser test');
    await asking.getByLabel('Percentage', { exact: true }).fill('10');
    await asking.getByLabel('One workspace', { exact: true }).check();
    await asking.getByLabel('Find a workspace', { exact: true }).fill(name);
    await asking.getByLabel('Which workspace', { exact: true }).selectOption({ label: name });
    await asking.getByLabel('Reason', { exact: true }).fill('Browser test');
    await asking.getByRole('button', { name: 'Ask a second person' }).click();
    await expect(toast(page, `${reference} waits for a second person`)).toBeVisible();
    await expect(heading(page, `Discount ${reference}`)).toBeVisible();
    await expect(main(page).getByText('Waiting for approval').first()).toBeVisible();
    await expect(button(page, 'End the discount')).toHaveCount(0);
    await expectSound(page);

    await main(page).getByRole('link', { name: 'Open the request' }).click();
    await expect(
      heading(page, `Put the discount ${reference} into force: 10% off the subscription`),
    ).toBeVisible();
    await button(page, 'Take back').click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Take back' }).click();
    await expect(toast(page, 'Request taken back')).toBeVisible();

    await main(page).getByRole('link', { name: 'Open the discount' }).click();
    await expect(heading(page, `Discount ${reference}`)).toBeVisible();
    await expect(main(page).getByText('Not approved').first()).toBeVisible();
    await expect(main(page).getByText(`asked for the discount ${reference}`)).toBeVisible();
    await expectSound(page);

    await setStaffRoles(staff, []);
  });
}
