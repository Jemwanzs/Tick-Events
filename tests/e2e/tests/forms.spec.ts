import { expect, test, type Page } from '@playwright/test';

import { expectAccessible, expectFits } from '../checks.ts';

// The gallery's sample form uses every field type. It sends nothing.
async function openForm(page: Page) {
  await page.goto('/gallery');
  const form = page.locator('form').filter({ has: page.getByLabel('Event name') });
  await expect(form).toBeVisible();
  return form;
}

test('a failed submit moves focus to a summary that links to each field', async ({ page }) => {
  const form = await openForm(page);
  await form.getByRole('button', { name: 'Check form' }).click();

  const summary = form.getByRole('group', { name: 'There is a problem' });
  await expect(summary).toBeFocused();
  const links = summary.getByRole('link');
  await expect(links).toHaveText([
    'Enter the event name',
    'Enter an email address, like name@example.com',
    'Enter the ticket price',
    'Enter the contact phone',
    'Enter the start time: date, time and time zone',
    'Choose a format',
    'Confirm that you understand this form is a sample',
  ]);
  await expectAccessible(page);

  // Each error is read with its field, and each link takes focus to the field.
  const name = form.getByLabel('Event name');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveAccessibleDescription('Enter the event name');
  await links.first().click();
  await expect(name).toBeFocused();

  await summary.getByRole('link', { name: 'Choose a format' }).click();
  await expect(form.getByRole('radio', { name: 'In person', exact: true })).toBeFocused();
});

test('an error clears as soon as the value is put right', async ({ page }) => {
  const form = await openForm(page);
  await form.getByRole('button', { name: 'Check form' }).click();
  const name = form.getByLabel('Event name');
  await name.fill('Harbour Lights');
  await expect(name).not.toHaveAttribute('aria-invalid');
  await expect(name).toHaveAccessibleDescription('');
});

test('money, phone and time become minor units, E.164 and a UTC instant', async ({ page }) => {
  const form = await openForm(page);
  await form.getByLabel('Event name').fill('Harbour Lights');
  await form.getByLabel('Contact email').fill('team@example.org');

  // Two decimal places for US dollars, three for Kuwaiti dinars.
  await form.getByLabel('Ticket price').fill('1250.505');
  await form.getByLabel('Ticket price').blur();
  await expect(form.getByLabel('Ticket price')).toHaveAccessibleDescription(
    /too many decimal places for USD/,
  );
  await form.getByLabel('Currency').selectOption('KWD');
  await form.getByLabel('Ticket price').fill('1250.505');
  await form.getByLabel('Ticket price').blur();
  await expect(form.getByLabel('Ticket price')).toHaveValue('1,250.505');

  await form.getByLabel('Country or region').selectOption('GB');
  await form.getByLabel('Number').fill('020 7183 8750');

  // A zone that changes its clocks, on a summer date.
  await form.getByLabel('Date').fill('2027-07-01');
  await form.getByLabel('Time', { exact: true }).fill('19:00');
  await form.getByLabel('Time zone').selectOption('Europe/London');

  await form.getByRole('radio', { name: 'Online', exact: true }).check();
  await form.getByLabel('I understand this form is a sample').check();
  await form.getByRole('button', { name: 'Check form' }).click();

  const result = page.getByRole('status').filter({ hasText: 'What would be sent' });
  const sent = JSON.parse((await result.locator('pre').textContent()) ?? '') as unknown;
  expect(sent).toEqual({
    name: 'Harbour Lights',
    email: 'team@example.org',
    currency: 'KWD',
    price: 1250505,
    phone: '+442071838750',
    start: {
      local: '2027-07-01T19:00',
      timeZone: 'Europe/London',
      instant: '2027-07-01T18:00:00Z',
    },
    format: 'online',
    reminders: true,
    confirm: true,
  });
});

test('a time the clocks skip is refused with a reason', async ({ page }) => {
  const form = await openForm(page);
  await form.getByLabel('Date').fill('2027-03-28');
  await form.getByLabel('Time', { exact: true }).fill('01:30');
  await form.getByLabel('Time zone').selectOption('Europe/London');
  await form.getByRole('button', { name: 'Check form' }).click();
  await expect(form.getByLabel('Date')).toHaveAccessibleDescription(
    /In the time zone where the event happens\. The clocks go forward in Europe\/London/,
  );
});

test('the switch and checkboxes are named and work by keyboard', async ({ page }) => {
  const form = await openForm(page);
  const reminders = form.getByRole('switch', { name: 'Send reminders to buyers' });
  await expect(reminders).toBeChecked();
  await reminders.focus();
  await page.keyboard.press('Space');
  await expect(reminders).not.toBeChecked();

  const online = form.getByRole('radio', { name: 'Online', exact: true });
  await form.getByRole('radio', { name: 'In person', exact: true }).focus();
  await page.keyboard.press('Space');
  await page.keyboard.press('ArrowDown');
  await expect(online).toBeChecked();
});

for (const theme of ['light', 'dark'] as const) {
  test(`forms with errors pass the audit and fit 320px in ${theme} mode`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: theme });
    await page.setViewportSize({ width: 320, height: 640 });
    const form = await openForm(page);
    await form.getByRole('button', { name: 'Check form' }).click();
    await expectAccessible(page);
    await expectFits(page);
  });
}

test.describe('by touch', () => {
  test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

  test('a whole choice row can be tapped', async ({ page }) => {
    const form = await openForm(page);
    await form.getByText('In person and online').tap();
    await expect(form.getByRole('radio', { name: 'In person and online' })).toBeChecked();
    const box = await form.getByText('In person and online').locator('..').boundingBox();
    expect(box?.height).toBeGreaterThanOrEqual(44 - 0.01);
  });
});
