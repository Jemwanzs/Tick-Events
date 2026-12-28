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
  await page.goto('/console/integrations');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Integrations')).toBeVisible();
  return email;
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`staff add a provider and its credentials wait for approval, unseen, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
  }) => {
    test.setTimeout(180_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);
    await expect(main(page).getByText('Nothing here is connected or checked yet')).toBeVisible();
    await expectSound(page);

    // Each run its own provider, since earlier runs leave theirs.
    const provider = `Test provider ${String(Date.now())}`;
    const secret = `typed-secret-${crypto.randomUUID()}`;
    await button(page, 'Add an integration').click();
    const adding = page.getByRole('dialog');
    await adding.getByLabel('Provider', { exact: true }).fill(provider);
    await adding.getByLabel('Category', { exact: true }).selectOption('payments');
    await adding.getByRole('radio', { name: 'Sandbox' }).check();
    await adding.getByLabel(/^Countries it works in/).fill('gh, ng');
    await adding.getByLabel('Reason', { exact: true }).fill('Preparing payments');
    await adding.getByRole('button', { name: 'Add an integration' }).click();
    await expect(toast(page, `${provider} was added. It has no credentials yet.`)).toBeVisible();
    await expect(heading(page, `${provider} (Sandbox)`)).toBeVisible();
    await expect(main(page).getByText('Available for configuration')).toBeVisible();
    await expect(
      main(page).getByText('Not checked: no connection to this provider exists yet'),
    ).toBeVisible();
    await expectSound(page);

    // Credentials go into password fields, are sealed, and wait for a second person.
    await button(page, 'Enter credentials').click();
    const form = page.getByRole('dialog');
    await form.getByLabel(/^Name/).fill('secretKey');
    await form.getByLabel('Value', { exact: true }).fill(secret);
    await expect(form.getByLabel('Value', { exact: true })).toHaveAttribute('type', 'password');
    await form.getByLabel('Reason', { exact: true }).fill('Sandbox account opened');
    await form.getByRole('button', { name: 'Send for approval' }).click();
    await expect(toast(page, /were sealed and wait for approval\./)).toBeVisible();
    await expect(page).toHaveURL(/\/console\/approvals\//);
    await expect(
      main(page).getByText(`New credentials for ${provider} (Sandbox): secretKey`),
    ).toBeVisible();
    expect(await page.content()).not.toContain(secret);

    await page.goBack();
    await expect(heading(page, `${provider} (Sandbox)`)).toBeVisible();
    await expect(main(page).getByText('New credentials wait for approval')).toBeVisible();
    // Tabs on a wide screen, a list to choose from on a phone.
    if (width < 640) {
      await main(page).getByLabel('About this integration').selectOption({ label: 'Credentials' });
    } else {
      await main(page).getByRole('tab', { name: 'Credentials' }).click();
    }
    await expect(main(page).getByText('New credentials wait for a second person')).toBeVisible();
    expect(await page.content()).not.toContain(secret);
    await expectSound(page);

    await setStaffRoles(staff, []);
  });
}
