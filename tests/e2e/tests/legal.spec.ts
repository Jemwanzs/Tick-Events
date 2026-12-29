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
  await page.goto('/console/legal');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Legal documents')).toBeVisible();
  return email;
}

/**
 * One document of a kind exists for an audience and a place, and browsers that run
 * together share a database, as retries do. Each browser, width and retry takes a kind
 * and audience of its own.
 */
const KINDS = [
  ['privacy_notice', 'Privacy notice'],
  ['cookie_policy', 'Cookie policy'],
  ['acceptable_use', 'Acceptable use policy'],
  ['refund_policy', 'Refund policy framework'],
  ['data_processing', 'Data processing agreement'],
  ['organizer_agreement', 'Organizer agreement'],
] as const;
const AUDIENCES: Record<string, string> = {
  chromium: 'Everyone',
  firefox: 'Organizers',
  webkit: 'Attendees',
};

for (const [index, [width, height, colorScheme]] of (
  [
    [320, 568, 'light'],
    [1280, 800, 'dark'],
  ] as const
).entries()) {
  test(`staff add a legal document, record its review and ask a second person to publish it, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
  }, testInfo) => {
    test.setTimeout(180_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const staff = await platformOwner(page);
    await expect(main(page).getByText('Nothing is published unreviewed')).toBeVisible();
    await expectSound(page);

    const [, kind] = KINDS[index * 3 + Math.min(testInfo.retry, 2)] ?? KINDS[0];
    const audience = AUDIENCES[testInfo.project.name] ?? 'Everyone';
    const run = String(Date.now());
    const reference = `e2e-${run}`;
    const title = `${kind} ${run}`;

    await main(page).getByRole('link', { name: 'Add a document' }).click();
    await expect(heading(page, 'Add a document')).toBeVisible();
    const form = main(page);
    await form.getByRole('button', { name: 'Add a document' }).click();
    await expect(form.getByText('Give the document a reference.')).toBeVisible();
    await form.getByLabel('Reference', { exact: true }).fill(reference);
    await form.getByLabel('Kind', { exact: true }).selectOption({ label: kind });
    await form.getByLabel('Written for', { exact: true }).selectOption({ label: audience });
    await form.getByLabel('Title', { exact: true }).fill(title);
    await form
      .getByLabel('Text', { exact: true })
      .fill('These words are for a browser test.\n\nThey are never published.');
    await form.getByLabel('When an account is made', { exact: true }).check();
    await form.getByLabel('Reason', { exact: true }).fill('Browser test');
    await form.getByRole('button', { name: 'Add a document' }).click();
    await expect(toast(page, `${title} was added as a draft`)).toBeVisible();
    await expect(heading(page, `${title}, version 1`)).toBeVisible();
    await expect(main(page).getByText('This draft has not been reviewed')).toBeVisible();
    await expect(main(page).getByText('They are never published.')).toBeVisible();
    await expect(button(page, 'Ask to publish')).toHaveCount(0);
    await expectSound(page);

    await button(page, 'Record the review').click();
    const reviewing = page.getByRole('dialog');
    await reviewing.getByLabel('Who reviewed it', { exact: true }).fill('Sample Name, counsel');
    await reviewing.getByRole('button', { name: 'Record the review' }).click();
    await expect(toast(page, 'The review of version 1 was recorded')).toBeVisible();
    await expect(main(page).getByText('These words', { exact: true })).toBeVisible();

    await button(page, 'Ask to publish').click();
    const asking = page.getByRole('dialog');
    await asking.getByLabel('Reason', { exact: true }).fill('Browser test');
    await asking.getByRole('button', { name: 'Ask a second person' }).click();
    await expect(toast(page, 'Version 1 waits for a second person')).toBeVisible();
    await expect(heading(page, `Publish version 1 of ${title} (${reference})`)).toBeVisible();
    await button(page, 'Take back').click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Take back' }).click();
    await expect(toast(page, 'Request taken back')).toBeVisible();

    // The approver reads the very version; taken back, it is still a draft to edit.
    await main(page).getByRole('link', { name: 'Read the version to publish' }).click();
    await expect(heading(page, `${title}, version 1`)).toBeVisible();
    await expect(main(page).getByRole('link', { name: 'Edit the draft' })).toBeVisible();
    await expectSound(page);

    await setStaffRoles(staff, []);
  });
}
