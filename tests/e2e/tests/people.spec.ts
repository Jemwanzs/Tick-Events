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

/** Someone made a platform owner, signed in again with a code. */
async function platformOwner(page: Page): Promise<string> {
  const email = newAddress();
  await registerAndConfirm(page, mailbox, email);
  const app = await turnOnTwoStep(page);
  await setStaffRoles(email, ['platform_owner']);
  await page.goto('/console/people');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Platform users')).toBeVisible();
  return email;
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`staff find an account by its address, restrict it and restore it at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
    browser,
  }) => {
    test.setTimeout(150_000);
    // Someone with an account, in a browser of their own.
    const context = await browser.newContext({ colorScheme, viewport: { width, height } });
    const person = await context.newPage();
    const address = newAddress();
    await registerAndConfirm(person, mailbox, address);
    // Nothing of the console for them.
    await person.goto('/console/people');
    await expect(heading(person, 'Page not found')).toBeVisible();

    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);

    // The register finds them by their whole address, and shows it masked.
    const search = width < 640 ? await openFilters(page) : main(page);
    await search.getByLabel('Search by name, or a whole email address').fill(address);
    if (width < 640) await page.getByRole('button', { name: 'Show results' }).click();
    const masked = `${address.slice(0, 1)}•••@example.org`;
    await expect(main(page).getByText(masked).first()).toBeVisible();
    await expect(main(page).getByText(address)).toHaveCount(0);
    await expectSound(page);
    await main(page).getByRole('link', { name: 'Amara' }).first().click();
    await expect(heading(page, 'Amara')).toBeVisible();
    await expect(main(page).getByText("Tick'Events account")).toBeVisible();
    await expectSound(page);

    // Restricted, with a reason.
    await main(page).getByRole('link', { name: 'Restrict account' }).click();
    await expect(heading(page, 'Restrict account')).toBeVisible();
    await button(page, 'Restrict account').click();
    await expect(main(page).getByText('Say why.').first()).toBeVisible();
    await expectSound(page);
    await field(page, 'Reason').fill('The person reported the account taken over');
    await button(page, 'Restrict account').click();
    await expect(toast(page, 'The account of Amara is restricted.')).toBeVisible();
    await expect(heading(page, 'Amara')).toBeVisible();
    await expect(main(page).getByText('Restricted since')).toBeVisible();
    await expectSound(page);

    // Their next request finds them signed out, and signing in does not work.
    await person.goto('/account');
    await expect(heading(person, 'Welcome back.')).toBeVisible();
    await signIn(person, address, FIRST);
    await expect(main(person).getByText('The email address or password is wrong')).toBeVisible();

    // Restored, with a reason; the person signs in again and is told what happened.
    await main(page).getByRole('link', { name: 'Restore account' }).click();
    await expect(heading(page, 'Restore account')).toBeVisible();
    await field(page, 'Reason').fill('The person secured their email');
    await button(page, 'Restore account').click();
    await expect(toast(page, 'The account of Amara works again.')).toBeVisible();
    await section(page, width, 'Activity');
    const records = main(page).getByRole('listitem');
    await expect(records.first()).toContainText('Amara restored an account');
    await expect(records.nth(1)).toContainText('Amara restricted an account');
    await expectSound(page);

    await signIn(person, address, FIRST);
    await expect(heading(person, 'Your profile')).toBeVisible();
    await person.goto('/account/activity');
    await expect(main(person).getByText("Account restricted by Tick'Events").first()).toBeVisible();
    await expect(main(person).getByText("Account restored by Tick'Events").first()).toBeVisible();
    await context.close();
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
