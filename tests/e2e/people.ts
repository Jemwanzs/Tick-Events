import { randomUUID } from 'node:crypto';

import { expect, type Page } from '@playwright/test';

import { Authenticator } from './authenticator.ts';
import { expectAccessible, expectFits, expectTouchTargets, settle } from './checks.ts';
import type { Mailbox } from './mailbox.ts';

/** What the tests of the account pages share: people who register and sign in. */

export const FIRST = 'harbour lamp seven kites';
export const SECOND = 'violet engine under rain';

export const newAddress = () => `p-${randomUUID().slice(0, 8)}@example.org`;
export const heading = (page: Page, name: string) =>
  page.getByRole('heading', { level: 1, name, exact: true });
export const main = (page: Page) => page.getByRole('main');
export const button = (page: Page, name: string) =>
  main(page).getByRole('button', { name, exact: true });
export const field = (page: Page, name: string) => main(page).getByLabel(name, { exact: true });

/** What every step must do, at this width and in this theme. */
export async function expectSound(page: Page) {
  await settle(page);
  await expectFits(page);
  await expectTouchTargets(page);
  await expectAccessible(page);
}

export async function register(page: Page, email: string, password = FIRST) {
  await page.goto('/create-account');
  await field(page, 'First name').fill('Amara');
  await field(page, 'Email address').fill(email);
  await field(page, 'Password').fill(password);
  await field(page, 'Repeat the password').fill(password);
  await button(page, 'Create account').click();
  await expect(heading(page, 'Check your email')).toBeVisible();
}

export async function registerAndConfirm(page: Page, mailbox: Mailbox, email: string) {
  await register(page, email);
  await page.goto(await mailbox.link(email, 'confirm-email'));
  await field(page, 'Password').fill(FIRST);
  await button(page, 'Confirm and sign in').click();
  await expect(heading(page, 'Your profile')).toBeVisible();
}

export async function signIn(page: Page, email: string, password: string) {
  await field(page, 'Email address').fill(email);
  await field(page, 'Password').fill(password);
  await button(page, 'Sign in').click();
}

/** Turns on two-step sign-in. Returns the app that gives the codes. */
export async function turnOnTwoStep(page: Page): Promise<Authenticator> {
  await page.goto('/account/security/two-step');
  await button(page, 'Set up').click();
  await expect(heading(page, "Add Tick'Events to your app")).toBeVisible();
  const app = new Authenticator(await main(page).locator('code').innerText());
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Turn on').click();
  await button(page, 'I have saved them').click();
  await expect(main(page).getByText('You have 10 recovery codes left.')).toBeVisible();
  return app;
}

/** Someone who may create and join workspaces, which all need two-step sign-in (D-288). */
export async function registerForWorkspaces(
  page: Page,
  mailbox: Mailbox,
  email: string,
): Promise<Authenticator> {
  await registerAndConfirm(page, mailbox, email);
  return turnOnTwoStep(page);
}
