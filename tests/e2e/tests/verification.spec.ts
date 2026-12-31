import { expect, test, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { addWorkspace, ensureMarket, setStaffRoles } from '../database.ts';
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
    await section(page, width, 'Organizer types');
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

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`compliance opens a case, records what was received, reviews and verifies it, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
  }) => {
    test.setTimeout(180_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await compliance(page);
    await ensureMarket('GB', 'GBP', 'Europe/London', staff);

    // Each run its own type and workspace, since a workspace has one open case at a time.
    const run = String(Date.now());
    const typeName = `Society ${run}`;
    const workspace = `Harbour ${run}`;
    await addWorkspace(workspace);

    await section(page, width, 'Organizer types');
    await button(page, 'Add a type').click();
    const adding = page.getByRole('dialog');
    await adding.getByLabel('Key', { exact: true }).fill(`society_${run}`);
    await adding.getByLabel('Name', { exact: true }).fill(typeName);
    await adding.getByLabel('Description', { exact: true }).fill('A members’ society');
    await adding.getByLabel('Organization or institution', { exact: true }).check();
    await adding.getByLabel('Reason', { exact: true }).fill('Browser test');
    await adding.getByRole('button', { name: 'Add a type' }).click();
    await expect(toast(page, `Type ${typeName} added.`)).toBeVisible();

    // Without a requirement that applies, a case would open as not required.
    await section(page, width, 'Requirements');
    await button(page, 'Add a requirement').click();
    const requiring = page.getByRole('dialog');
    await requiring.getByLabel('Key', { exact: true }).fill(`constitution_${run}`);
    await requiring.getByLabel('Name', { exact: true }).fill(`Constitution ${run}`);
    await requiring
      .getByLabel('What is provided and checked', { exact: true })
      .fill('The society’s constitution and its officers');
    await requiring.getByLabel('A statement to confirm', { exact: true }).check();
    await requiring
      .getByLabel('Organizer type', { exact: true })
      .selectOption({ label: `${typeName} (Organization or institution)` });
    await requiring.getByLabel('Every organizer it matches', { exact: true }).check();
    await requiring.getByLabel('Reason', { exact: true }).fill('Browser test');
    await requiring.getByRole('button', { name: 'Add a requirement' }).click();
    await expect(toast(page, `Requirement Constitution ${run} added.`)).toBeVisible();

    await section(page, width, 'Cases');
    await button(page, 'Open a case').click();
    const opening = page.getByRole('dialog');
    await opening.getByLabel('Find a workspace', { exact: true }).fill(workspace);
    await opening.getByLabel('Which workspace', { exact: true }).selectOption({ label: workspace });
    await opening
      .getByLabel('Organizer type', { exact: true })
      .selectOption({ label: `${typeName} (Organization or institution)` });
    await opening.getByLabel('Country code', { exact: true }).fill('gb');
    await opening.getByLabel('Reason', { exact: true }).fill('Onboarding call');
    await expectSound(page);
    await opening.getByRole('button', { name: 'Open a case' }).click();
    await expect(toast(page, 'Case opened')).toBeVisible();
    await expect(
      page.getByRole('heading', { name: new RegExp(`^V-\\d+: ${workspace}$`) }),
    ).toBeVisible();
    await expect(main(page).getByText('Not submitted', { exact: true })).toBeVisible();
    await expect(main(page).getByText(`Constitution ${run}`, { exact: true })).toBeVisible();
    await expectSound(page);

    await button(page, 'Record what was received').click();
    const receiving = page.getByRole('dialog');
    await receiving
      .getByLabel('What was received', { exact: true })
      .fill('Constitution seen on a video call');
    await receiving.getByRole('button', { name: 'Record what was received' }).click();
    await expect(toast(page, /^Recorded what was received for V-\d+$/)).toBeVisible();
    await expect(main(page).getByText('Pending review', { exact: true })).toBeVisible();

    await button(page, 'Start the review').click();
    await page.getByRole('dialog').getByRole('button', { name: 'Start the review' }).click();
    await expect(toast(page, /^Started reviewing V-\d+$/)).toBeVisible();
    await expect(main(page).getByText('Under review', { exact: true })).toBeVisible();

    await button(page, 'Verify').click();
    const verifying = page.getByRole('dialog');
    await verifying
      .getByLabel('What was checked', { exact: true })
      .fill('Constitution and officers match the workspace');
    await verifying.getByLabel('Reason', { exact: true }).fill('All checked');
    await expectSound(page);
    await verifying.getByRole('button', { name: 'Verify' }).click();
    await expect(toast(page, /^Verified V-\d+$/)).toBeVisible();
    await expect(main(page).getByText('Verified', { exact: true })).toBeVisible();
    await expect(main(page).getByRole('button', { name: 'Verify' })).toHaveCount(0);

    const history = main(page).getByRole('region', { name: 'Steps taken' });
    await expect(history.getByText(/verified the workspace$/)).toBeVisible();
    await expect(history.getByText(/started the review$/)).toBeVisible();
    await expect(history.getByText(/recorded what was received$/)).toBeVisible();
    await expect(history.getByText(/opened the case$/)).toBeVisible();
    await expectSound(page);

    // The queue shows it verified.
    await main(page).getByRole('link', { name: 'Back to verification' }).click();
    await expect(heading(page, 'Verification')).toBeVisible();
    await expect(main(page).getByText(workspace)).toBeVisible();

    await setStaffRoles(staff, []);
  });
}
