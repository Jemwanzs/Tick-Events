import path from 'node:path';

import { expect, test, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { Authenticator } from '../authenticator.ts';
import { settle } from '../checks.ts';
import { Mailbox } from '../mailbox.ts';
import { button, field, FIRST, heading, main, newAddress, register, signIn } from '../people.ts';

/**
 * The screenshots of the Phase 03 completion report (P004 §47 J). Every person is invented.
 * The screens that show a two-step key, its QR code or recovery codes are never taken.
 */

const api = new ApiProcess();
const mailbox = new Mailbox();
const folder = path.resolve(
  import.meta.dirname,
  '../../../docs/08-quality-assurance/evidence/phase-03',
);
const PHONE =
  'Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Mobile Safari/537.36';

test.beforeAll(async () => {
  await api.start();
  mailbox.start();
});
test.afterAll(async () => {
  await mailbox.stop();
  await api.stop();
});

const LOOKS = [
  { name: 'mobile-light', width: 390, height: 844, colorScheme: 'light' },
  { name: 'desktop-dark', width: 1280, height: 800, colorScheme: 'dark' },
] as const;

for (const look of LOOKS) {
  test(`Phase 03 screens, ${look.name}`, async ({ page, browser }) => {
    const { colorScheme, width, height } = look;
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const shoot = async (name: string, on: Page = page) => {
      await settle(on);
      await on.screenshot({
        path: path.join(folder, `${name}-${look.name}.jpg`),
        type: 'jpeg',
        quality: 80,
        fullPage: true,
      });
    };

    // Registration, sign-in and recovery, before anyone is signed in.
    await page.goto('/create-account');
    await expect(button(page, 'Create account')).toBeVisible();
    await shoot('registration');
    await page.goto('/sign-in');
    await expect(heading(page, 'Welcome back.')).toBeVisible();
    await shoot('sign-in');
    await main(page).getByRole('link', { name: 'Forgot your password?' }).click();
    await expect(heading(page, 'Forgot your password?')).toBeVisible();
    await shoot('password-recovery');

    // Email verification: the message is sent, and its link asks for the password.
    const email = newAddress();
    await register(page, email);
    await shoot('verification-sent');
    await page.goto(await mailbox.link(email, 'confirm-email'));
    await expect(button(page, 'Confirm and sign in')).toBeVisible();
    await shoot('verification-link');
    await field(page, 'Password').fill(FIRST);
    await button(page, 'Confirm and sign in').click();
    await expect(heading(page, 'Your profile')).toBeVisible();

    // Account security with a second session, from a phone.
    const phone = await (
      await browser.newContext({ userAgent: PHONE, timezoneId: 'UTC' })
    ).newPage();
    await phone.goto('/sign-in');
    await signIn(phone, email, FIRST);
    await expect(heading(phone, 'Your profile')).toBeVisible();
    await page.goto('/account/security');
    await expect(page.getByRole('heading', { level: 3, name: 'Chrome on Android' })).toBeVisible();
    await shoot('account-security');
    await phone.context().close();

    // Two-step sign-in: the start, and the end. The key and the codes are not taken.
    await page.goto('/account/security/two-step');
    await expect(button(page, 'Set up')).toBeVisible();
    await shoot('two-step-start');
    await button(page, 'Set up').click();
    await expect(heading(page, "Add Tick'Events to your app")).toBeVisible();
    const app = new Authenticator(await main(page).locator('code').innerText());
    await field(page, 'Code').fill(await app.code());
    await button(page, 'Turn on').click();
    await expect(heading(page, 'Save your recovery codes')).toBeVisible();
    await button(page, 'I have saved them').click();
    await expect(main(page).getByText('You have 10 recovery codes left.')).toBeVisible();
    await shoot('two-step-on');

    // Two workspaces, so the switcher offers the other.
    for (const name of ['Harbour Lights Festival', 'Riverside Book Fair']) {
      await page.goto('/workspaces/new');
      await field(page, 'Workspace name').fill(name);
      await button(page, 'Create workspace').click();
      await expect(heading(page, 'Overview')).toBeVisible();
    }
    const workspace = new URL(page.url()).pathname;
    await page.getByRole('button', { name: 'Change workspace' }).click();
    await expect(page.getByRole('menuitem', { name: 'Harbour Lights Festival' })).toBeVisible();
    await shoot('workspace-switcher');
    await page.keyboard.press('Escape');

    // Someone joins, so the register and the history have more than the owner.
    const guest = newAddress();
    await page.goto(`${workspace}/invitations/new`);
    await field(page, 'Email address').fill(guest);
    await main(page).getByRole('checkbox', { name: 'Support' }).check();
    await button(page, 'Send invitation').click();
    await expect(heading(page, 'Invitations')).toBeVisible();
    const joining = await browser.newContext({
      colorScheme,
      viewport: { width, height },
      timezoneId: 'UTC',
    });
    const other = await joining.newPage();
    // A name of their own, so that the history tells the two apart.
    await other.goto('/create-account');
    await field(other, 'First name').fill('Jonas');
    await field(other, 'Email address').fill(guest);
    await field(other, 'Password').fill(FIRST);
    await field(other, 'Repeat the password').fill(FIRST);
    await button(other, 'Create account').click();
    await expect(heading(other, 'Check your email')).toBeVisible();
    await other.goto(await mailbox.link(guest, 'confirm-email'));
    await field(other, 'Password').fill(FIRST);
    await button(other, 'Confirm and sign in').click();
    await expect(heading(other, 'Your profile')).toBeVisible();
    await other.goto(await mailbox.link(guest, 'invitation'));
    await button(other, 'Join workspace').click();
    await expect(heading(other, 'Overview')).toBeVisible();
    await joining.close();

    await page.goto(`${workspace}/people`);
    const joined = main(page).getByRole('link', { name: 'Jonas', exact: true });
    await expect(joined).toBeVisible();
    await shoot('people');
    await page.goto(`${workspace}/roles`);
    await expect(main(page).getByRole('link', { name: 'Support' })).toBeVisible();
    await shoot('roles');
    await main(page).getByRole('link', { name: 'Support' }).click();
    await expect(heading(page, 'Support')).toBeVisible();
    await shoot('role');
    await page.goto(`${workspace}/people`);
    await joined.click();
    await expect(main(page).getByRole('checkbox', { name: 'Support' })).toBeVisible();
    await shoot('member-access');
    await page.goto(`${workspace}/security`);
    await expect(heading(page, 'Security')).toBeVisible();
    await shoot('workspace-security');
    await page.goto(`${workspace}/history`);
    await expect(main(page).getByRole('listitem').first()).toBeVisible();
    await shoot('history');
    await page.goto(`${workspace}/settings`);
    await expect(main(page).getByRole('button', { name: 'Close workspace' })).toBeVisible();
    await shoot('settings');
  });
}
