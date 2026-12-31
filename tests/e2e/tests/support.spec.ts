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

/** A support administrator, signed in again with a code. */
async function agent(page: Page): Promise<string> {
  const email = newAddress();
  await registerAndConfirm(page, mailbox, email);
  const app = await turnOnTwoStep(page);
  await setStaffRoles(email, ['support_administrator']);
  await page.goto('/console/support');
  await expect(heading(page, 'Welcome back.')).toBeVisible();
  await signIn(page, email, FIRST);
  await field(page, 'Code').fill(await app.code());
  await button(page, 'Sign in').click();
  await expect(heading(page, 'Support')).toBeVisible();
  return email;
}

for (const [width, height, colorScheme] of [
  [320, 568, 'light'],
  [1280, 800, 'dark'],
] as const) {
  test(`a person opens a case, support replies, the person answers and support resolves it, at ${String(width)}px in ${colorScheme} mode`, async ({
    page,
    browser,
  }) => {
    test.setTimeout(180_000);
    await page.emulateMedia({ colorScheme });
    await page.setViewportSize({ width, height });
    const subject = `Code never arrives ${String(Date.now())}`;

    // The person, in a browser of their own.
    const context = await browser.newContext({ colorScheme, viewport: { width, height } });
    const person = await context.newPage();
    const email = newAddress();
    await registerAndConfirm(person, mailbox, email);
    await person.goto('/account/support');
    await expect(heading(person, 'Support')).toBeVisible();
    await expect(main(person).getByText('No support cases yet')).toBeVisible();
    await expectSound(person);
    await main(person).getByRole('link', { name: 'New case' }).click();
    await expect(heading(person, 'New support case')).toBeVisible();
    await field(person, 'What it is about').selectOption({ label: 'Account access' });
    await field(person, 'Subject').fill(subject);
    await field(person, 'Your message').fill('The sign-in code never arrives on my phone.');
    await expectSound(person);
    await button(person, 'Open the case').click();
    await expect(toast(person, 'Your case was opened')).toBeVisible();
    await expect(
      person.getByRole('heading', { name: new RegExp(`^S-\\d+: ${subject}$`) }),
    ).toBeVisible();
    await expect(main(person).getByText('Open', { exact: true })).toBeVisible();
    await expectSound(person);
    const address = person.url();

    // Support finds it in the queue, takes it and replies.
    const staff = await agent(page);
    // On a phone the filters wait behind a button.
    if (width < 640) await page.getByRole('button', { name: 'Filters' }).click();
    const filters = width < 640 ? page.getByRole('dialog', { name: 'Filters' }) : main(page);
    await filters.getByLabel('Subject or reference', { exact: true }).fill(subject);
    if (width < 640) await page.getByRole('button', { name: 'Show results' }).click();
    await main(page)
      .getByRole('link', { name: /^S-\d+$/ })
      .first()
      .click();
    await expect(
      page.getByRole('heading', { name: new RegExp(`^S-\\d+: ${subject}$`) }),
    ).toBeVisible();
    await expect(
      main(page).getByText('Only staff read these notes. The person never sees them.'),
    ).toBeVisible();
    await expectSound(page);
    await button(page, 'Start work').click();
    await page.getByRole('dialog').getByRole('button', { name: 'Start work' }).click();
    await expect(toast(page, /^Work on S-\d+ started$/)).toBeVisible();
    await field(page, 'Reply to the person').fill('Which phone and browser do you use?');
    await button(page, 'Send the reply').click();
    await expect(toast(page, /^Reply on S-\d+ sent$/)).toBeVisible();
    await field(page, 'New note').fill('Mail provider was slow this morning.');
    await button(page, 'Add the note').click();
    await expect(toast(page, /^Note on S-\d+ added$/)).toBeVisible();
    await expect(main(page).getByText('Waiting for the person', { exact: true })).toBeVisible();

    // The email names the case and links to it, without the words.
    const replied = await mailbox.message(email, "Tick'Events support replied");
    expect(replied).toMatch(/S-\d+/);
    expect(replied).toContain(address.replace(/^https?:\/\/[^/]+/, ''));
    expect(replied).not.toContain('Which phone');

    // The person reads the reply signed by support, never the note, and answers.
    await person.reload();
    await expect(main(person).getByText('Waiting for you', { exact: true })).toBeVisible();
    await expect(main(person).getByText("Tick'Events support", { exact: true })).toBeVisible();
    await expect(main(person).getByText('Which phone and browser do you use?')).toBeVisible();
    await expect(main(person).getByText('Mail provider was slow')).toHaveCount(0);
    await field(person, 'Your reply').fill('An older Android phone, with Firefox.');
    await button(person, 'Send').click();
    await expect(toast(person, 'Your message was sent')).toBeVisible();
    await expect(main(person).getByText('In progress', { exact: true })).toBeVisible();

    // Support resolves it; the person is told and reads the resolution.
    await page.reload();
    await expect(main(page).getByText('An older Android phone, with Firefox.')).toBeVisible();
    await button(page, 'Resolve').click();
    const resolving = page.getByRole('dialog');
    await resolving
      .getByLabel('Resolution', { exact: true })
      .fill('The mail provider recovered; a new code arrives within a minute.');
    await expectSound(page);
    await resolving.getByRole('button', { name: 'Resolve' }).click();
    await expect(toast(page, /^S-\d+ resolved$/)).toBeVisible();
    const history = main(page).getByRole('region', { name: 'History' });
    await expect(history.getByText(/resolved the case$/)).toBeVisible();
    await expect(history.getByText(/started work$/)).toBeVisible();
    await expect(history.getByText(/opened the case$/)).toBeVisible();
    await expectSound(page);

    const resolved = await mailbox.message(email, "Your Tick'Events support case is resolved");
    expect(resolved).not.toContain('mail provider recovered');
    await person.reload();
    await expect(main(person).getByText("Tick'Events support resolved this case")).toBeVisible();
    await expect(main(person).getByText(/a new code arrives within a minute/)).toBeVisible();
    await expectSound(person);

    // Closing ends it; a closed case takes no reply.
    await button(person, 'Close this case').click();
    await person.getByRole('dialog').getByRole('button', { name: 'Close this case' }).click();
    await expect(toast(person, /^Case S-\d+ closed$/)).toBeVisible();
    await expect(main(person).getByText('This case is closed')).toBeVisible();
    await expect(field(person, 'Your reply')).toHaveCount(0);

    await context.close();
    await setStaffRoles(staff, []);
  });
}
