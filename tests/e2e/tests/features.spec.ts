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
  await page.goto('/console/features');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Feature flags')).toBeVisible();
  return email;
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`staff add a flag, give one workspace a rule, switch it and stop it, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
  }) => {
    test.setTimeout(180_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);
    await expect(main(page).getByText("No part of Tick'Events reads a flag yet")).toBeVisible();
    await expectSound(page);

    // Each run its own flag and workspace, since earlier runs leave theirs.
    const run = String(Date.now());
    const key = `e2e.flag_${run}`;
    const name = `Flagged ${run}`;
    await addWorkspace(name);

    await button(page, 'Add a flag').click();
    const adding = page.getByRole('dialog');
    await adding.getByLabel('Key', { exact: true }).fill(key);
    await adding.getByLabel('Description', { exact: true }).fill('A flag for a browser test');
    await adding.getByLabel('Reason', { exact: true }).fill('Browser test');
    await adding.getByRole('button', { name: 'Add a flag' }).click();
    await expect(toast(page, `Flag ${key} added. It is off for everyone.`)).toBeVisible();
    await expect(heading(page, `Flag ${key}`)).toBeVisible();
    await expect(
      main(page).getByText('No rules. The setting for everyone else decides.'),
    ).toBeVisible();
    await expectSound(page);

    await button(page, 'Add a rule').click();
    const ruling = page.getByRole('dialog');
    await ruling.getByLabel('Find a workspace', { exact: true }).fill(name);
    await ruling.getByLabel('Which workspace', { exact: true }).selectOption({ label: name });
    await ruling.getByLabel('On', { exact: true }).check();
    await ruling.getByLabel('Reason', { exact: true }).fill('Pilot organizer');
    await ruling.getByRole('button', { name: 'Add a rule' }).click();
    await expect(toast(page, `Rule added to ${key}.`)).toBeVisible();
    // A table when wide, a list of cards on a phone.
    await expect(main(page).getByRole('link', { name })).toBeVisible();

    await button(page, 'Switch on for everyone else').click();
    const switching = page.getByRole('dialog');
    await switching.getByLabel('Reason', { exact: true }).fill('Ready for all');
    await switching.getByRole('button', { name: 'Switch on for everyone else' }).click();
    await expect(toast(page, `Flag ${key} changed.`)).toBeVisible();
    await expect(button(page, 'Switch off for everyone else')).toBeVisible();

    await button(page, 'Stop for everyone').click();
    const stopping = page.getByRole('dialog');
    await stopping.getByLabel('Reason', { exact: true }).fill('Incident');
    await stopping.getByRole('button', { name: 'Stop for everyone' }).click();
    await expect(button(page, 'Resume')).toBeVisible();
    await expect(main(page).getByText(/Off for everyone, whatever the rules say/)).toBeVisible();
    await expectSound(page);

    if (width < 640) {
      await main(page).getByLabel('Flag sections').selectOption({ label: 'Activity' });
    } else {
      await main(page).getByRole('tab', { name: 'Activity' }).click();
    }
    await expect(
      main(page).getByText(`stopped the feature flag ${key} for everyone`),
    ).toBeVisible();
    await expect(
      main(page).getByText(`added a workspace rule to the feature flag ${key}`),
    ).toBeVisible();

    await setStaffRoles(staff, []);
  });
}
