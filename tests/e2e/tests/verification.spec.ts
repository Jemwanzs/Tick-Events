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

/** A compliance administrator, signed in again with a code. */
async function compliance(page: Page): Promise<string> {
  const email = newAddress();
  await registerAndConfirm(page, mailbox, email);
  const app = await turnOnTwoStep(page);
  await setStaffRoles(email, ['compliance_administrator']);
  await page.goto('/console/verification');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Verification')).toBeVisible();
  return email;
}

/** Opens a section: tabs when wide, a list on a phone. */
async function section(page: Page, width: number, name: string) {
  if (width < 640) {
    await main(page).getByLabel('Verification sections').selectOption({ label: name });
  } else {
    await main(page).getByRole('tab', { name }).click();
  }
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`compliance adds a type and a requirement, sees what applies, and retires it, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
  }) => {
    test.setTimeout(180_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await compliance(page);
    await expect(
      main(page).getByText("Verification by Tick'Events is not regulatory approval"),
    ).toBeVisible();
    await expectSound(page);

    // Each run its own keys and names, since earlier runs leave theirs.
    const run = String(Date.now());
    const typeName = `Trader ${run}`;
    const requirementName = `Licence ${run}`;

    await button(page, 'Add a type').click();
    const adding = page.getByRole('dialog');
    await adding.getByLabel('Key', { exact: true }).fill(`trader_${run}`);
    await adding.getByLabel('Name', { exact: true }).fill(typeName);
    await adding.getByLabel('Description', { exact: true }).fill('One person trading alone');
    await adding.getByLabel('Registered business', { exact: true }).check();
    await adding.getByLabel('Reason', { exact: true }).fill('Browser test');
    await adding.getByRole('button', { name: 'Add a type' }).click();
    await expect(toast(page, `Type ${typeName} added.`)).toBeVisible();
    await expect(main(page).getByText(typeName, { exact: true })).toBeVisible();

    await section(page, width, 'Requirements');
    await button(page, 'Add a requirement').click();
    const requiring = page.getByRole('dialog');
    await requiring.getByLabel('Key', { exact: true }).fill(`licence_${run}`);
    await requiring.getByLabel('Name', { exact: true }).fill(requirementName);
    await requiring
      .getByLabel('What is provided and checked', { exact: true })
      .fill('A copy of the trading licence, in the organizer’s name');
    await requiring.getByLabel('A document to upload', { exact: true }).check();
    await requiring
      .getByLabel('Organizer type', { exact: true })
      .selectOption({ label: `${typeName} (Registered business)` });
    await requiring.getByLabel('Only organizers who sell tickets', { exact: true }).check();
    await requiring.getByLabel('Reason', { exact: true }).fill('Browser test');
    await expectSound(page);
    await requiring.getByRole('button', { name: 'Add a requirement' }).click();
    await expect(toast(page, `Requirement ${requirementName} added.`)).toBeVisible();
    await expect(main(page).getByText(requirementName, { exact: true })).toBeVisible();

    // A free organizer of the type is not asked for it; one who sells tickets is.
    await section(page, width, 'What applies');
    await main(page)
      .getByLabel('Organizer type', { exact: true })
      .selectOption({ label: `${typeName} (Registered business)` });
    await button(page, 'Show what applies').click();
    const answer = main(page)
      .getByRole('status')
      .filter({ hasText: /Nothing would be asked|appl(y|ies)/ });
    await expect(answer).toBeVisible();
    await expect(main(page).getByText(`${requirementName}: A document to upload`)).toBeHidden();
    await main(page).getByLabel('Sells tickets', { exact: true }).check();
    await button(page, 'Show what applies').click();
    await expect(main(page).getByText(`${requirementName}: A document to upload`)).toBeVisible();
    await expectSound(page);

    await section(page, width, 'Requirements');
    await main(page)
      .getByRole('button', { name: `Actions for ${requirementName}` })
      .click();
    await page.getByRole('menuitem', { name: 'Retire' }).click();
    const retiring = page.getByRole('dialog');
    await retiring.getByLabel('Reason', { exact: true }).fill('Replaced');
    await retiring.getByRole('button', { name: 'Retire' }).click();
    await expect(toast(page, `Requirement ${requirementName} retired.`)).toBeVisible();

    await main(page)
      .getByRole('button', { name: `Actions for ${requirementName}` })
      .click();
    await expect(page.getByRole('menuitem', { name: 'Retire' })).toHaveCount(0);
    await page.getByRole('menuitem', { name: 'Details and history' }).click();
    const details = page.getByRole('dialog');
    await expect(details.getByText(/retired the verification requirement/)).toBeVisible();
    await expect(details.getByText(/added the verification requirement/)).toBeVisible();
    await expectSound(page);

    await setStaffRoles(staff, []);
  });
}
