import { randomUUID } from 'node:crypto';

import { expect, test, type Locator, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { expectAccessible, expectFits, expectTouchTargets } from '../checks.ts';
import { Mailbox } from '../mailbox.ts';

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

const FIRST = 'harbour lamp seven kites';
const SECOND = 'violet engine under rain';

const newAddress = () => `p-${randomUUID().slice(0, 8)}@example.org`;
const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name });
const main = (page: Page) => page.getByRole('main');
const button = (page: Page, name: string) => main(page).getByRole('button', { name, exact: true });
const field = (page: Page, name: string) => main(page).getByLabel(name, { exact: true });

/** What every step must do, at this width and in this theme. */
async function expectSound(page: Page) {
  await page.evaluate(() => document.fonts.ready);
  await expectFits(page);
  await expectTouchTargets(page);
  await expectAccessible(page);
}

async function register(page: Page, email: string, password = FIRST) {
  await page.goto('/create-account');
  await field(page, 'First name').fill('Amara');
  await field(page, 'Email address').fill(email);
  await field(page, 'Password').fill(password);
  await field(page, 'Repeat the password').fill(password);
  await button(page, 'Create account').click();
  await expect(heading(page, 'Check your email')).toBeVisible();
}

async function registerAndConfirm(page: Page, email: string) {
  await register(page, email);
  await page.goto(await mailbox.link(email, 'confirm-email'));
  await field(page, 'Password').fill(FIRST);
  await button(page, 'Confirm and sign in').click();
  await expect(heading(page, 'Your profile')).toBeVisible();
}

async function signIn(page: Page, email: string, password: string) {
  await field(page, 'Email address').fill(email);
  await field(page, 'Password').fill(password);
  await button(page, 'Sign in').click();
}

for (const [width, height] of [
  [320, 568],
  [1280, 800],
] as const) {
  for (const colorScheme of ['light', 'dark'] as const) {
    test(`an account from first visit to recovery at ${String(width)}px in ${colorScheme} mode`, async ({
      page,
    }) => {
      test.setTimeout(120_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const email = newAddress();

      // Register, with a mistake first.
      await page.goto('/create-account');
      await button(page, 'Create account').click();
      await expect(page.getByRole('group', { name: 'There is a problem' })).toBeFocused();
      await expectSound(page);
      await register(page, email);
      await expectSound(page);

      // An address that is not confirmed yet cannot sign in.
      await page.goto('/sign-in');
      await expectSound(page);
      await signIn(page, email, FIRST);
      await expect(page.getByRole('alert')).toContainText('The email address or password is wrong');
      await expectSound(page);

      // Confirm with the link in the message. Its secret leaves the address bar.
      const link = await mailbox.link(email, 'confirm-email');
      await page.goto(link);
      await expect(heading(page, 'Confirm your email address')).toBeVisible();
      await expect(page).toHaveURL(/\/confirm-email$/);
      await expectSound(page);
      await field(page, 'Password').fill(FIRST);
      await button(page, 'Confirm and sign in').click();

      // The profile, saved by the real API.
      await expect(heading(page, 'Your profile')).toBeVisible();
      await expectSound(page);
      await field(page, 'Last name (optional)').fill('Okafor');
      await field(page, 'Country or region (optional)').selectOption('JP');
      await field(page, 'Time zone').selectOption('Asia/Tokyo');
      await button(page, 'Save changes').click();
      await expect(page.getByText('All changes saved')).toBeVisible();
      await page.reload();
      await expect(field(page, 'Last name (optional)')).toHaveValue('Okafor');
      await expect(field(page, 'Time zone')).toHaveValue('Asia/Tokyo');

      // A link works once.
      await page.goto(link);
      await field(page, 'Password').fill(FIRST);
      await button(page, 'Confirm and sign in').click();
      await expect(heading(page, 'Get a new link')).toBeVisible();
      await expectSound(page);

      // Sign out, then find the account closed.
      await page.goto('/account');
      await button(page, 'Sign out').click();
      await expect(heading(page, 'Welcome back.')).toBeVisible();
      await page.goto('/account');
      await expect(heading(page, 'Welcome back.')).toBeVisible();

      // Recover.
      await main(page).getByRole('link', { name: 'Forgot your password?' }).click();
      // The page before has a field of the same name.
      await expect(heading(page, 'Forgot your password?')).toBeVisible();
      await field(page, 'Email address').fill(email);
      // By Enter: Firefox now and then drops a mouse press just after a page change,
      // before any script sees it.
      await field(page, 'Email address').press('Enter');
      await expect(heading(page, 'Check your email')).toBeVisible();
      await page.goto(await mailbox.link(email, 'reset-password'));
      await expect(page).toHaveURL(/\/reset-password$/);
      await field(page, 'New password').fill('password1234567');
      await field(page, 'Repeat the password').fill('password1234567');
      await button(page, 'Set new password').click();
      await expect(field(page, 'New password')).toHaveAccessibleDescription(
        /Many people use this password/,
      );
      await expectSound(page);
      await field(page, 'New password').fill(SECOND);
      await field(page, 'Repeat the password').fill(SECOND);
      await button(page, 'Set new password').click();
      await expect(heading(page, 'Your password is changed')).toBeVisible();
      await expectSound(page);

      // It did not sign in, and only the new password does.
      await main(page).getByRole('link', { name: 'Sign in' }).click();
      await expect(heading(page, 'Welcome back.')).toBeVisible();
      await signIn(page, email, FIRST);
      await expect(page.getByRole('alert')).toContainText('password is wrong');
      await signIn(page, email, SECOND);
      await expect(heading(page, 'Your profile')).toBeVisible();
    });
  }
}

test('an address with an account gets the same answer, and a different message', async ({
  page,
}) => {
  const email = newAddress();
  await registerAndConfirm(page, email);
  // The password of the account must not change.
  await register(page, email, SECOND);
  await page.goto('/account');
  await button(page, 'Sign out').click();
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, SECOND);
  await expect(page.getByRole('alert')).toContainText('password is wrong');
  await signIn(page, email, FIRST);
  await expect(heading(page, 'Your profile')).toBeVisible();
});

test('works with a keyboard alone', async ({ page, browserName }) => {
  const email = newAddress();
  await registerAndConfirm(page, email);
  // Safari's Tab key skips links by default, on any site. Focus those directly.
  const tabTo = async (target: Locator) => {
    const isLink = (await target.getAttribute('href')) !== null;
    if (browserName === 'webkit' && isLink) await target.focus();
    else await page.keyboard.press('Tab');
    await expect(target).toBeFocused();
  };

  await button(page, 'Sign out').focus();
  await page.keyboard.press('Enter');
  await expect(heading(page, 'Welcome back.')).toBeVisible();

  await field(page, 'Email address').focus();
  await page.keyboard.type(email);
  await tabTo(field(page, 'Password'));
  await page.keyboard.type(FIRST);
  await tabTo(main(page).getByRole('button', { name: 'Show Password' }));
  await page.keyboard.press('Space');
  await expect(field(page, 'Password')).toHaveAttribute('type', 'text');
  await tabTo(main(page).getByRole('link', { name: 'Forgot your password?' }));
  await tabTo(field(page, 'Keep me signed in'));
  await page.keyboard.press('Space');
  await expect(field(page, 'Keep me signed in')).toBeChecked();
  await tabTo(button(page, 'Sign in'));
  await page.keyboard.press('Enter');
  await expect(heading(page, 'Your profile')).toBeVisible();
  await expect(page.getByRole('main')).toBeFocused();
});

test('signing out in one tab closes the account in another', async ({ page, context }) => {
  await registerAndConfirm(page, newAddress());
  const other = await context.newPage();
  await other.goto('/account');
  await button(other, 'Sign out').click();
  await expect(heading(other, 'Welcome back.')).toBeVisible();
  await other.close();
  // What the browser tells a tab that comes back into view.
  await page.evaluate(() =>
    document.dispatchEvent(new Event('visibilitychange', { bubbles: true })),
  );
  await expect(heading(page, 'Welcome back.')).toBeVisible();
});

test('a normal build has no account pages', async ({ page }) => {
  await page.goto('http://127.0.0.1:4174/');
  await expect(heading(page, 'Great experiences start here.')).toBeVisible();
  await expect(page.getByRole('navigation')).toHaveCount(0);
  for (const path of ['create-account', 'sign-in', 'confirm-email', 'reset-password', 'account']) {
    await page.goto(`http://127.0.0.1:4174/${path}`);
    await expect(heading(page, 'Page not found')).toBeVisible();
  }
});
