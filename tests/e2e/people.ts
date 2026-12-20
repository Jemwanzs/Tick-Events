import { randomUUID } from 'node:crypto';

import { expect, type Page } from '@playwright/test';

import { expectAccessible, expectFits, expectTouchTargets } from './checks.ts';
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
  await page.evaluate(() => document.fonts.ready);
  // Halfway through its fade-in a dialog is see-through, and its text too pale.
  await expect(page.locator('[data-entering], [data-exiting]')).toHaveCount(0);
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
