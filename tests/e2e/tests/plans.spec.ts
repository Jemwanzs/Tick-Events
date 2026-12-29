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
  await page.goto('/console/plans');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Plans')).toBeVisible();
  return email;
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`staff draft a plan and its publication waits for a second person, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
  }) => {
    test.setTimeout(180_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);
    await expect(main(page).getByText('Nothing is charged yet')).toBeVisible();
    await expectSound(page);

    // Each run its own plan, since earlier runs leave theirs.
    const reference = `e2e-${String(Date.now())}`;
    await button(page, 'Add a plan').click();
    const adding = page.getByRole('dialog');
    await adding.getByLabel('Reference', { exact: true }).fill(reference);
    await adding.getByLabel('Name', { exact: true }).fill('Trial tier');
    await adding.getByLabel('Billing', { exact: true }).selectOption('monthly');
    await adding.getByLabel('Reason', { exact: true }).fill('Proposed example, not a price');
    await adding.getByRole('button', { name: 'Add a plan' }).click();
    await expect(toast(page, 'Trial tier was added as a draft')).toBeVisible();
    await expect(page).toHaveURL(/\/versions\/[^/]+\/edit$/);
    const save = button(page, 'Save the draft');
    await expect(save).toBeVisible();
    await expectSound(page);

    // A price in a currency of no decimal places, and a fee rate.
    await main(page)
      .getByLabel(/^Countries/)
      .fill('ug, gh');
    await button(page, 'Add a price').click();
    await main(page).getByLabel('Currency', { exact: true }).fill('ugx');
    await main(page).getByLabel('Base amount', { exact: true }).fill('150000');
    await main(page).getByLabel('Fee on each ticket', { exact: true }).fill('2.5');
    await main(page).getByLabel('Active events', { exact: true }).check();
    await main(page).getByLabel('Limit for Active events').fill('5');
    await save.click();
    await expect(toast(page, 'Draft 1 was saved')).toBeVisible();
    await expect(heading(page, 'Trial tier, version 1')).toBeVisible();
    const prices = main(page).getByRole('region', { name: 'Prices', exact: true });
    await expect(prices.getByText(/150,000/)).toBeVisible();
    await expect(prices.getByText('2.5%')).toBeVisible();
    await expect(main(page).getByText('Up to 5')).toBeVisible();
    await expectSound(page);

    // A quote from the one calculator, with a rounding rule chosen for it (D-219, D-323).
    const quote = main(page).getByRole('region', { name: 'Work out a quote' });
    await quote.getByLabel('Rounding rule', { exact: true }).selectOption({ label: 'Always up' });
    await quote.getByLabel(/^Ticket price/).fill('10001');
    await quote.getByRole('button', { name: 'Work it out' }).click();
    const answer = quote.getByRole('status');
    await expect(answer.getByText('The quote, with Always up')).toBeVisible();
    // 2.5% of UGX 10,001 is 250.025, rounded up to 251.
    await expect(answer.getByText(/251/)).toHaveCount(2);
    await expectSound(page);

    // A contract plan lists no prices, so it can be published without an enabled currency.
    await page.getByRole('link', { name: 'Change the draft' }).click();
    await expect(save).toBeVisible();
    await main(page)
      .getByLabel(/^Billing/)
      .selectOption('contract');
    await save.click();
    // The first save's message may still be showing.
    await expect(toast(page, 'Draft 1 was saved').last()).toBeVisible();
    await expect(main(page).getByText(/A contract plan has no listed prices/)).toBeVisible();

    await button(page, 'Ask to publish').click();
    const asking = page.getByRole('dialog');
    await asking.getByLabel('Reason', { exact: true }).fill('Ready for review');
    await asking.getByRole('button', { name: 'Ask a second person' }).click();
    await expect(toast(page, /waits for a second person/)).toBeVisible();
    await expect(page).toHaveURL(/\/console\/approvals\//);
    await expect(
      main(page).getByText(`Publish version 1 of the plan Trial tier (${reference})`),
    ).toBeVisible();
    await expectSound(page);

    await page.goBack();
    await expect(heading(page, 'Trial tier, version 1')).toBeVisible();
    await expect(
      main(page).getByText("A request to publish this plan's draft is waiting for a second person"),
    ).toBeVisible();
    await expect(page.getByRole('link', { name: 'Change the draft' })).toHaveCount(0);

    await setStaffRoles(staff, []);
  });
}
