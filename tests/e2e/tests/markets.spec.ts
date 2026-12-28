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
  await page.goto('/console/markets');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Countries and markets')).toBeVisible();
  return email;
}

/** The first choice of a list that is not its placeholder. Earlier runs may have taken others. */
async function firstChoice(page: Page, label: string): Promise<string> {
  const value = await page
    .getByLabel(label, { exact: true })
    .locator('option:not([value=""])')
    .first()
    .getAttribute('value');
  if (!value) throw new Error(`${label} offers nothing`);
  return value;
}

function randomRegion(): string {
  const letter = () => String.fromCharCode(65 + Math.floor(Math.random() * 26));
  return `${letter()}${letter()}`;
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`staff prepare a country, and opening it waits for approval, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
  }) => {
    // Three registers in one journey: slow browsers need longer than one page does.
    test.setTimeout(240_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);
    await expect(main(page).getByText('Markets do not limit anything yet')).toBeVisible();
    await expectSound(page);

    // A currency from the ISO list, with a reason.
    await page.goto('/console/currencies');
    await expect(heading(page, 'Currencies')).toBeVisible();
    await button(page, 'Add a currency').click();
    const adding = page.getByRole('dialog');
    const code = await firstChoice(page, 'Currency');
    await adding.getByLabel('Currency', { exact: true }).selectOption(code);
    await adding.getByLabel('Reason', { exact: true }).fill('Needed for a pilot market');
    await adding.getByRole('button', { name: 'Add a currency' }).click();
    await expect(toast(page, `${code} is added.`)).toBeVisible();
    await expectSound(page);

    // A language, recorded without claiming the interface speaks it.
    const tag = `en-${randomRegion()}`;
    await page.goto('/console/languages');
    await expect(heading(page, 'Languages')).toBeVisible();
    await expect(
      main(page).getByText('Listing a language does not translate the interface'),
    ).toBeVisible();
    await button(page, 'Add a language').click();
    const language = page.getByRole('dialog');
    await language.getByLabel('Language tag', { exact: true }).fill(tag);
    await language.getByLabel('Reason', { exact: true }).fill('Needed for a pilot market');
    await language.getByRole('button', { name: 'Add a language' }).click();
    await expect(toast(page, `${tag} is added.`)).toBeVisible();
    await expectSound(page);

    // A country prepared as planned; its calling code comes with it.
    await page.goto('/console/markets/new');
    await expect(heading(page, 'Prepare a country')).toBeVisible();
    const country = await firstChoice(page, 'Country');
    await field(page, 'Country').selectOption(country);
    await expect(field(page, 'Telephone country code')).toHaveValue(/^\+\d+$/);
    await main(page)
      .getByRole('checkbox', { name: new RegExp(`^${code} ·`) })
      .check();
    await field(page, 'Default currency').selectOption(code);
    await main(page)
      .getByRole('checkbox', { name: new RegExp(`\\(${tag}\\)$`) })
      .check();
    await field(page, 'Default language').selectOption(tag);
    await main(page).getByLabel('Add time zone', { exact: true }).selectOption('UTC');
    await button(page, 'Add time zone').click();
    await field(page, 'Default time zone').selectOption('UTC');
    await field(page, 'Reason').fill('Pilot with two organizers');
    await button(page, 'Prepare the country').click();
    await expect(toast(page, /is prepared as a planned market\./)).toBeVisible();
    await expect(main(page).getByText('Planned').first()).toBeVisible();
    await expectSound(page);

    // Internal testing opens nothing to the public, so it applies at once.
    await main(page).getByRole('link', { name: 'Change state' }).click();
    await expect(heading(page, 'Change state')).toBeVisible();
    await main(page).getByRole('radio', { name: 'Internal testing' }).check();
    await field(page, 'Reason').fill('Ready for our own checks');
    await button(page, 'Change state').click();
    await expect(toast(page, /^The state of .+ is changed\.$/)).toBeVisible();
    await expect(main(page).getByText('Internal testing').first()).toBeVisible();

    // A pilot opens it, so it is a request for someone else to approve.
    await main(page).getByRole('link', { name: 'Change state' }).click();
    await expect(heading(page, 'Change state')).toBeVisible();
    await main(page).getByRole('radio', { name: 'Pilot' }).check();
    await main(page).getByRole('switch', { name: 'Organizer registration' }).check();
    await field(page, 'Reason').fill('Two organizers have agreed to try it');
    await button(page, 'Change state').click();
    await expect(toast(page, /further waits for approval\./)).toBeVisible();
    await expect(page).toHaveURL(/\/console\/approvals\//);
    await expectSound(page);

    await setStaffRoles(staff, []);
  });
}
