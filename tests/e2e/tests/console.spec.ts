import { expect, test, type Page } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { endAllStaffRoles, resetPlatformSetting, setStaffRoles, userId } from '../database.ts';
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

/** The console's menu: the sidebar on a wide screen, behind "Menu" on a phone. */
async function consoleMenu(page: Page, width: number) {
  if (width < 640) {
    await page.getByRole('button', { name: 'Menu', exact: true }).click();
    return page.getByRole('dialog', { name: 'Platform console' });
  }
  return page.getByRole('navigation', { name: 'Platform console' });
}

async function closeMenu(page: Page, width: number) {
  if (width < 640) await page.keyboard.press('Escape');
}

for (const [width, height] of [
  [320, 568],
  [1280, 800],
] as const) {
  for (const colorScheme of ['light', 'dark'] as const) {
    const look = `at ${String(width)}px in ${colorScheme} mode`;

    test(`the console opens to staff only, with their own areas ${look}`, async ({ page }) => {
      test.setTimeout(120_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const email = newAddress();
      await registerAndConfirm(page, mailbox, email);
      const app = await turnOnTwoStep(page);

      // Someone who is not staff finds nothing there.
      await page.goto('/console');
      await expect(heading(page, 'Page not found')).toBeVisible();
      await page.goto('/console/audit');
      await expect(heading(page, 'Page not found')).toBeVisible();

      // Appointed: signed out, then back in with a code, to where they were going.
      await setStaffRoles(email, ['platform_owner']);
      await page.goto('/console');
      await expect(heading(page, 'Welcome back.')).toBeVisible();
      await signIn(page, email, FIRST);
      await expect(heading(page, 'Enter your code')).toBeVisible();
      await field(page, 'Code').fill(await app.code());
      await button(page, 'Sign in').click();
      await expect(heading(page, 'Platform console')).toBeVisible();
      await expect(main(page).getByText('Platform owner')).toBeVisible();
      await expectSound(page);

      const menu = await consoleMenu(page, width);
      await expect(menu.getByRole('link', { name: 'Home' })).toBeVisible();
      await menu.getByRole('link', { name: 'Audit log' }).click();
      await expect(heading(page, 'Audit log')).toBeVisible();
      // Newest first. Every person in these tests is called Amara, so take this one's record.
      const newest = main(page).getByRole('listitem').first();
      await expect(newest).toContainText('The server appointed Amara to the platform staff');
      await expect(newest).toContainText('Role: Platform owner');
      await expectSound(page);

      // The staff register, and this person's own access history.
      const again = await consoleMenu(page, width);
      await again.getByRole('link', { name: 'Staff' }).click();
      await expect(heading(page, 'Staff')).toBeVisible();
      await expectSound(page);
      await expect(main(page).getByRole('link', { name: 'Amara' }).first()).toBeVisible();
      // Every test person is called Amara, so open this one's page by its id.
      await page.goto(`/console/staff/${await userId(email)}`);
      await expect(page.getByRole('heading', { name: 'Access history' })).toBeVisible();
      await expect(main(page).getByText(email)).toBeVisible();
      await expect(main(page).getByRole('listitem').first()).toContainText(
        'The server appointed Amara to the platform staff',
      );
      await expectSound(page);

      // A role that reads no history: no such item, and the page says why.
      await setStaffRoles(email, ['support_administrator']);
      await page.goto('/console');
      await expect(main(page).getByText('Support administrator')).toBeVisible();
      await expect(
        main(page).getByRole('link', { name: 'Organizers and workspaces' }),
      ).toBeVisible();
      const narrower = await consoleMenu(page, width);
      await expect(narrower.getByRole('link', { name: 'Home' })).toBeVisible();
      await expect(narrower.getByRole('link', { name: 'Audit log' })).toHaveCount(0);
      await closeMenu(page, width);
      await page.goto('/console/audit');
      await expect(main(page).getByText('Your roles do not include this')).toBeVisible();
      await expectSound(page);

      // No role left: a missing page again, at the next request.
      await setStaffRoles(email, []);
      await page.goto('/console');
      await expect(heading(page, 'Page not found')).toBeVisible();
    });

    test(`an owner tightens a setting at once and asks before loosening it ${look}`, async ({
      page,
    }) => {
      test.setTimeout(120_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      await resetPlatformSetting('security.staff_idle_minutes', 30);
      await endAllStaffRoles();
      const email = newAddress();
      await registerAndConfirm(page, mailbox, email);
      const app = await turnOnTwoStep(page);
      await setStaffRoles(email, ['platform_owner']);
      await page.goto('/console/settings');
      await signIn(page, email, FIRST);
      await field(page, 'Code').fill(await app.code());
      await button(page, 'Sign in').click();
      await expect(heading(page, 'General settings')).toBeVisible();
      await expectSound(page);

      // Safer: a shorter time before sign-out applies at once, and the history says so.
      await page.getByRole('link', { name: 'Change Sign-out after no use' }).click();
      await expect(heading(page, 'Sign-out after no use')).toBeVisible();
      await field(page, 'New value, in minutes').fill('25');
      await field(page, 'Why').fill('Shorter sessions on shared desks');
      await button(page, 'Save change').click();
      await expect(page.getByText('Setting changed')).toBeVisible();
      // Newest first; earlier runs of this test changed the same setting.
      await expect(main(page).getByRole('listitem').first()).toContainText(
        '30 minutes → 25 minutes',
      );

      // Looser: a longer time waits for approval, and the setting stays as it is.
      await field(page, 'New value, in minutes').fill('40');
      await field(page, 'Why').fill('Long reviews time out');
      await button(page, 'Save change').click();
      await expect(page.getByText(/Sent for approval/)).toBeVisible();
      await expectSound(page);

      const menu = await consoleMenu(page, width);
      await menu.getByRole('link', { name: 'Approvals' }).click();
      await expect(heading(page, 'Approvals')).toBeVisible();
      await expectSound(page);
      // On a phone the notices cover the list, and pause while the pointer rests on them,
      // as it does after the menu closes. A finger does not rest.
      await page.mouse.move(0, 0);
      await expect(
        page.getByRole('region', { name: 'Notifications' }).getByRole('listitem'),
      ).toHaveCount(0, { timeout: 20_000 });
      await main(page)
        .getByRole('link', { name: 'Change Sign-out after no use from 25 minutes to 40 minutes' })
        .click();
      // Alone, the owner waits before approving it themselves, and is told so.
      await expect(main(page).getByText(/Nobody else may approve your request yet/)).toBeVisible();
      await expect(button(page, 'Approve')).toHaveCount(0);
      await expectSound(page);

      await button(page, 'Take back').click();
      await page.getByRole('alertdialog').getByRole('button', { name: 'Take back' }).click();
      await expect(page.getByText('Request taken back')).toBeVisible();
      await expect(main(page).getByText('Taken back')).toBeVisible();

      await page.goto('/console/settings');
      await expect(main(page).getByText('25 minutes')).toBeVisible();
      await setStaffRoles(email, []);
    });

    test(`an owner invites someone, who joins the staff from the link ${look}`, async ({
      page,
      browser,
    }) => {
      test.setTimeout(150_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const email = newAddress();
      const guest = newAddress();
      await registerAndConfirm(page, mailbox, email);
      const app = await turnOnTwoStep(page);
      await setStaffRoles(email, ['platform_owner']);
      await page.goto('/console/staff');
      await signIn(page, email, FIRST);
      await field(page, 'Code').fill(await app.code());
      await button(page, 'Sign in').click();
      await expect(heading(page, 'Staff')).toBeVisible();

      await main(page).getByRole('link', { name: 'Invite to the staff' }).click();
      await expect(heading(page, 'Invite to the staff')).toBeVisible();
      await expect(
        main(page).getByRole('group', { name: /Sent after someone else/ }),
      ).toBeVisible();
      await expectSound(page);
      await field(page, 'Email').fill(guest);
      await main(page).getByRole('checkbox', { name: 'Support administrator' }).check();
      await field(page, 'Reason').fill('Joins the support team');
      await button(page, 'Invite').click();
      await expect(page.getByText(`An invitation is on its way to ${guest}`)).toBeVisible();
      await expect(heading(page, 'Staff')).toBeVisible();
      await expect(main(page).getByText(guest).first()).toBeVisible();
      await expectSound(page);

      // The link says what it offers; joining needs that address and two-step sign-in.
      const context = await browser.newContext({ colorScheme, viewport: { width, height } });
      const other = await context.newPage();
      const link = await mailbox.link(guest, 'staff-invitation');
      await other.goto(link);
      await expect(heading(other, "Join the Tick'Events staff")).toBeVisible();
      await expect(other).toHaveURL(/\/staff-invitation$/);
      await expect(main(other).getByText(/Support administrator/)).toBeVisible();
      await expectSound(other);
      await registerAndConfirm(other, mailbox, guest);
      await turnOnTwoStep(other);
      await other.goto(link);
      await expectSound(other);
      await button(other, 'Join the staff').click();
      await expect(heading(other, 'Platform console')).toBeVisible();
      await expect(main(other).getByText('Support administrator')).toBeVisible();

      // It works once, and the register shows who joined.
      await other.goto(link);
      await expect(heading(other, 'This invitation no longer works')).toBeVisible();
      await context.close();
      await page.reload();
      await expect(main(page).getByText('Accepted').first()).toBeVisible();
      await setStaffRoles(email, []);
      await setStaffRoles(guest, []);
    });

    test(`an owner changes a colleague's roles, suspends and restores them ${look}`, async ({
      page,
      browser,
    }) => {
      test.setTimeout(150_000);
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      const email = newAddress();
      const colleague = newAddress();
      const context = await browser.newContext({ colorScheme, viewport: { width, height } });
      const other = await context.newPage();
      await registerAndConfirm(other, mailbox, colleague);
      const otherApp = await turnOnTwoStep(other);
      await setStaffRoles(colleague, ['support_administrator']);
      await registerAndConfirm(page, mailbox, email);
      const app = await turnOnTwoStep(page);
      await setStaffRoles(email, ['platform_owner']);
      const member = `/console/staff/${await userId(colleague)}`;
      await page.goto(member);
      await signIn(page, email, FIRST);
      await field(page, 'Code').fill(await app.code());
      await button(page, 'Sign in').click();
      await expect(main(page).getByText('Support administrator').first()).toBeVisible();

      await main(page).getByRole('link', { name: 'Change roles' }).click();
      await expect(heading(page, 'Change roles')).toBeVisible();
      await expect(main(page).getByText('Roles now: Support administrator.')).toBeVisible();
      await expectSound(page);
      await main(page).getByRole('checkbox', { name: 'Auditor' }).check();
      await field(page, 'Reason').fill('Covers audits as well');
      await button(page, 'Change roles').click();
      await expect(page.getByText(/^The roles of .+ changed\.$/)).toBeVisible();
      await expect(main(page).getByText('Support administrator, Auditor').first()).toBeVisible();

      // Suspending stops their access at once and keeps their roles.
      await main(page).getByRole('link', { name: 'Suspend' }).click();
      await expect(heading(page, 'Suspend')).toBeVisible();
      await expectSound(page);
      await field(page, 'Reason').fill('Laptop reported stolen');
      await button(page, 'Suspend').click();
      await expect(page.getByText(/ is suspended\.$/)).toBeVisible();
      await expect(main(page).getByText('Suspended').first()).toBeVisible();
      await expectSound(page);
      // Signed out everywhere; signed in again, the console is not there for them.
      await other.goto('/console');
      await expect(heading(other, 'Welcome back.')).toBeVisible();
      await signIn(other, colleague, FIRST);
      await field(other, 'Code').fill(await otherApp.code());
      await button(other, 'Sign in').click();
      await expect(heading(other, 'Page not found')).toBeVisible();

      await main(page).getByRole('link', { name: 'Restore access' }).click();
      await field(page, 'Reason').fill('Laptop found');
      await button(page, 'Restore access').click();
      await expect(page.getByText(/^The access of .+ is restored\.$/)).toBeVisible();
      await expect(main(page).getByText('Active').first()).toBeVisible();
      await context.close();
      await setStaffRoles(email, []);
      await setStaffRoles(colleague, []);
    });
  }
}
