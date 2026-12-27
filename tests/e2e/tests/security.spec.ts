import { expect, test, type Browser, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { Authenticator } from '../authenticator.ts';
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
  SECOND,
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

const PHONE =
  'Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Mobile Safari/537.36';

const toast = (page: Page, text: string | RegExp) =>
  page.getByRole('region', { name: 'Notifications' }).getByText(text);

/** The same person, signed in with another browser. */
async function onPhone(browser: Browser, email: string, password = FIRST): Promise<Page> {
  const context = await browser.newContext({ userAgent: PHONE });
  const page = await context.newPage();
  await page.goto('/sign-in');
  await signIn(page, email, password);
  await expect(heading(page, 'Your profile')).toBeVisible();
  return page;
}

async function expectOnRecord(page: Page, entries: string[]) {
  await page.goto('/account/activity');
  for (const entry of entries) {
    await expect(main(page).getByText(entry, { exact: true })).toBeVisible();
  }
}

for (const [width, height] of [
  [320, 568],
  [1280, 800],
] as const) {
  for (const colorScheme of ['light', 'dark'] as const) {
    const look = `at ${String(width)}px in ${colorScheme} mode`;

    test(`a session elsewhere is named and ended ${look}`, async ({ page, browser }) => {
      test.setTimeout(120_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const email = newAddress();
      await registerAndConfirm(page, mailbox, email);

      // A session in another browser is listed, and ends from here.
      const phone = await onPhone(browser, email);
      await page.goto('/account/security');
      await expect(heading(page, 'Security')).toBeVisible();
      const card = main(page)
        .getByRole('listitem')
        .filter({
          has: page.getByRole('heading', { level: 3, name: 'Chrome on Android' }),
        });
      await expect(card).toBeVisible();
      // The cards use the width of the page, as the cards above them do.
      const list = await main(page)
        .getByRole('list')
        .filter({ has: page.getByRole('heading', { level: 3, name: 'Chrome on Android' }) })
        .boundingBox();
      const section = await main(page).getByRole('region', { name: 'Your browsers' }).boundingBox();
      expect(list?.width).toBe(section?.width);
      await expectSound(page);
      await card.getByRole('button', { name: 'Rename Chrome on Android' }).click();
      const rename = page.getByRole('dialog', { name: 'Rename this browser' });
      await rename.getByLabel('Name (optional)').fill('My phone');
      await expectSound(page);
      await rename.getByRole('button', { name: 'Save name' }).click();
      await expect(page.getByRole('heading', { level: 3, name: 'My phone' })).toBeVisible();
      await main(page)
        .getByRole('button', { name: /^Sign out My phone, signed in/ })
        .click();
      const question = page.getByRole('alertdialog', { name: 'Sign out My phone?' });
      await expect(question.getByRole('button', { name: 'Cancel' })).toBeFocused();
      await expectSound(page);
      await question.getByRole('button', { name: 'Sign out' }).click();
      await expect(toast(page, 'My phone is signed out.')).toBeVisible();
      await phone.reload();
      await expect(heading(phone, 'Welcome back.')).toBeVisible();
      await phone.context().close();
      await expectOnRecord(page, ['A session was signed out', 'Account created']);
    });

    test(`an email address is changed ${look}`, async ({ page, browser }) => {
      test.setTimeout(120_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const email = newAddress();
      const newEmail = newAddress();
      await registerAndConfirm(page, mailbox, email);

      // After showing who it is.
      await page.goto('/account/security');
      await main(page).getByRole('link', { name: 'Change email address' }).click();
      await expect(heading(page, 'Change email address')).toBeVisible();
      await letConfirmationLapse(email);
      await field(page, 'New email address').fill(newEmail);
      await field(page, 'New email address').press('Enter');
      const identity = page.getByRole('dialog', { name: 'Confirm that it is you' });
      await identity.getByLabel('Current password', { exact: true }).fill(SECOND);
      await identity.getByRole('button', { name: 'Confirm' }).click();
      await expect(identity.getByRole('link', { name: /not your current password/ })).toBeVisible();
      await expectSound(page);
      await identity.getByLabel('Current password', { exact: true }).fill(FIRST);
      await identity.getByRole('button', { name: 'Confirm' }).click();
      await expect(heading(page, 'Check your email')).toBeVisible();
      await expectSound(page);

      // The link works only for the person who asked, so someone signed out signs in first.
      const link = await mailbox.link(newEmail, 'confirm-new-email');
      const phone = await (await browser.newContext({ userAgent: PHONE })).newPage();
      await phone.goto(link);
      await expect(heading(phone, 'Welcome back.')).toBeVisible();
      await expect(phone).toHaveURL(/\/sign-in$/);
      await signIn(phone, email, FIRST);
      await expect(heading(phone, 'Confirm your new address')).toBeVisible();
      await expect(phone).toHaveURL(/\/confirm-new-email$/);
      await page.goto(link);
      await expect(heading(page, 'Confirm your new address')).toBeVisible();
      await expectSound(page);
      await button(page, 'Use the new address').click();
      await expect(heading(page, 'Your email address is changed')).toBeVisible();
      await expect(main(page)).toContainText(newEmail);
      await expectSound(page);
      // It works once. From another page, so that the link opens afresh.
      await page.goto('/account');
      await page.goto(link);
      await button(page, 'Use the new address').click();
      await expect(heading(page, 'This link does not work')).toBeVisible();
      await expectSound(page);
      await expectOnRecord(page, ['Email address changed']);

      // Only the new address leads in from now on.
      await phone.context().clearCookies();
      await phone.goto('/sign-in');
      await signIn(phone, email, FIRST);
      await expect(phone.getByRole('alert')).toContainText('password is wrong');
      await signIn(phone, newEmail, FIRST);
      await expect(heading(phone, 'Your profile')).toBeVisible();
      await phone.context().close();
    });

    test(`two-step sign-in and a new password protect an account ${look}`, async ({ page }) => {
      test.setTimeout(120_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const email = newAddress();
      await registerAndConfirm(page, mailbox, email);

      // Two-step sign-in.
      await page.goto('/account/security/two-step');
      await expect(button(page, 'Set up')).toBeVisible();
      await expectSound(page);
      await button(page, 'Set up').click();
      await expect(heading(page, "Add Tick'Events to your app")).toBeVisible();
      await expect(main(page).getByRole('img', { name: /^QR code/ })).toBeVisible();
      await expectSound(page);
      const app = new Authenticator(await main(page).locator('code').innerText());
      await field(page, 'Code').fill('12345');
      await button(page, 'Turn on').click();
      await expect(field(page, 'Code')).toHaveAccessibleDescription(/not the code the app shows/);
      await field(page, 'Code').fill(await app.code());
      await button(page, 'Turn on').click();
      await expect(heading(page, 'Save your recovery codes')).toBeVisible();
      const codes = await main(page).locator('.recovery-codes li').allInnerTexts();
      expect(codes).toHaveLength(10);
      await expectSound(page);
      await button(page, 'I have saved them').click();
      await expect(main(page).getByText('You have 10 recovery codes left.')).toBeVisible();
      await expectSound(page);

      // The password now needs a code as well.
      await page.goto('/account/security/password');
      await expect(field(page, 'Code')).toBeVisible();
      await field(page, 'Current password').fill(FIRST);
      await field(page, 'Code').fill(await app.code());
      await field(page, 'New password').fill('password1234567');
      await field(page, 'Repeat the password').fill('password1234567');
      await button(page, 'Change password').click();
      await expect(field(page, 'New password')).toHaveAccessibleDescription(
        /Many people use this password/,
      );
      await expectSound(page);
      await field(page, 'Code').fill(codes[0] ?? '');
      await field(page, 'New password').fill(SECOND);
      await field(page, 'Repeat the password').fill(SECOND);
      await button(page, 'Change password').click();
      await expect(heading(page, 'Security')).toBeVisible();
      await expect(toast(page, /^Your password is changed/)).toBeVisible();
      await expect(main(page).getByText('On', { exact: true })).toBeVisible();

      await expectOnRecord(page, ['Password changed', 'Two-step sign-in turned on']);
      await expectSound(page);

      // Out everywhere. Only the new password, with a code, leads back in.
      await page.goto('/account/security');
      await button(page, 'Sign out everywhere').click();
      await page
        .getByRole('alertdialog')
        .getByRole('button', { name: 'Sign out everywhere' })
        .click();
      await expect(heading(page, 'Welcome back.')).toBeVisible();
      await signIn(page, email, FIRST);
      await expect(page.getByRole('alert')).toContainText('password is wrong');
      await signIn(page, email, SECOND);
      await expect(heading(page, 'Enter your code')).toBeVisible();
      await field(page, 'Code').fill(codes[1] ?? '');
      await button(page, 'Sign in').click();
      await expect(heading(page, 'Your profile')).toBeVisible();

      // Off again, after a question.
      await page.goto('/account/security/two-step');
      await expect(main(page).getByText('You have 8 recovery codes left.')).toBeVisible();
      await button(page, 'Turn off two-step sign-in').click();
      await page
        .getByRole('alertdialog')
        .getByRole('button', { name: 'Turn off two-step sign-in' })
        .click();
      await expect(button(page, 'Set up')).toBeVisible();
    });

    test(`a passkey signs in on its own ${look}`, async ({ page, browserName }) => {
      // Only Chromium can stand in for a device; real phones are checked by hand (GAP-032).
      test.skip(browserName !== 'chromium', 'needs a virtual authenticator');
      test.setTimeout(120_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const device = await page.context().newCDPSession(page);
      await device.send('WebAuthn.enable');
      await device.send('WebAuthn.addVirtualAuthenticator', {
        options: {
          protocol: 'ctap2',
          transport: 'internal',
          hasResidentKey: true,
          hasUserVerification: true,
          isUserVerified: true,
          automaticPresenceSimulation: true,
        },
      });
      const email = newAddress();
      await registerAndConfirm(page, mailbox, email);
      await turnOnTwoStep(page);

      await page.goto('/account/security/passkeys');
      await expect(main(page).getByText('You have no passkeys yet.')).toBeVisible();
      await expectSound(page);
      await button(page, 'Add a passkey').click();
      await expect(field(page, 'Name')).toHaveAccessibleDescription(/Give the passkey a name/);
      await field(page, 'Name').fill('This computer');
      await button(page, 'Add a passkey').click();
      await expect(
        toast(page, 'This computer is added. You can sign in with it now.'),
      ).toBeVisible();
      await expect(
        main(page).getByRole('heading', { level: 3, name: 'This computer' }),
      ).toBeVisible();
      await expectSound(page);

      // Signed out, the passkey alone signs in: no address, password or code.
      await page.goto('/account/security');
      await expect(main(page).getByText('1 passkey')).toBeVisible();
      await button(page, 'Sign out').click();
      await expect(heading(page, 'Welcome back.')).toBeVisible();
      await expectSound(page);
      await button(page, 'Sign in with a passkey').click();
      await expect(heading(page, 'Your profile')).toBeVisible();

      // Signing in with it confirmed who it is, so removing it asks nothing more.
      await page.goto('/account/security/passkeys');
      await button(page, 'Remove This computer').click();
      await page.getByRole('alertdialog').getByRole('button', { name: 'Remove' }).click();
      await expect(main(page).getByText('You have no passkeys yet.')).toBeVisible();
      await expectOnRecord(page, ['Passkey added', 'Passkey removed']);

      // The device still has it, but the account no longer takes it.
      await page.goto('/account/security');
      await button(page, 'Sign out').click();
      await button(page, 'Sign in with a passkey').click();
      await expect(page.getByRole('alert')).toContainText('That passkey was not accepted');
      await expectSound(page);
    });
  }
}

test('questions are answered with a keyboard alone', async ({ page }) => {
  const email = newAddress();
  await registerAndConfirm(page, mailbox, email);
  await page.goto('/account/security/two-step');
  await letConfirmationLapse(email);
  await button(page, 'Set up').focus();
  await page.keyboard.press('Enter');
  const identity = page.getByRole('dialog', { name: 'Confirm that it is you' });
  await expect(identity).toBeVisible();

  // Escape changes nothing, and focus goes back to where it was.
  await page.keyboard.press('Escape');
  await expect(identity).toBeHidden();
  await expect(button(page, 'Set up')).toBeFocused();
  await expect(page.getByRole('alert')).toHaveCount(0);

  await page.keyboard.press('Enter');
  await expect(identity).toBeVisible();
  await identity.getByLabel('Current password', { exact: true }).focus();
  await page.keyboard.type(FIRST);
  await page.keyboard.press('Enter');
  await expect(heading(page, "Add Tick'Events to your app")).toBeVisible();
  await expect(main(page)).toBeFocused();
});

test('removing the browser in use signs it out', async ({ page }) => {
  await registerAndConfirm(page, mailbox, newAddress());
  await page.goto('/account/security');
  await main(page)
    .getByRole('button', { name: /^Remove / })
    .click();
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText('You will be signed out here.');
  await question.getByRole('button', { name: 'Remove' }).click();
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await page.goto('/account/security');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
});
