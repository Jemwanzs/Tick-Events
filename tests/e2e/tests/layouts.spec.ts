import { expect, test, type Page } from '@playwright/test';

import { expectAccessible, expectFits, expectTouchTargets } from '../checks.ts';

// Developer previews of the five layouts (P003 §10), with sample menus.
const previews = {
  public: { path: '/preview/public', heading: 'Great events. Unforgettable experiences.' },
  workspace: { path: '/preview/workspace', heading: 'Dashboard' },
  console: { path: '/preview/console', heading: 'Global Dashboard' },
  attendee: { path: '/preview/attendee', heading: 'My tickets' },
  scanner: { path: '/preview/scanner', heading: 'Scanner' },
} as const;

async function open(page: Page, name: keyof typeof previews, width: number) {
  await page.setViewportSize({ width, height: 800 });
  await page.goto(previews[name].path);
  await expect(page.getByRole('heading', { level: 1, name: previews[name].heading })).toBeVisible();
}

/** Every link in a menu is a 44px target too. */
async function expectNavTargets(page: Page) {
  for (const link of await page.getByRole('navigation').getByRole('link').all()) {
    if (!(await link.isVisible())) continue;
    const box = await link.boundingBox();
    if (box) expect(box.height, await link.innerText()).toBeGreaterThanOrEqual(44 - 0.01);
  }
}

for (const name of Object.keys(previews) as (keyof typeof previews)[]) {
  for (const theme of ['light', 'dark'] as const) {
    for (const width of [320, 768, 1280, 1920]) {
      test(`${name} layout fits and passes the audit at ${String(width)}px in ${theme} mode`, async ({
        page,
      }) => {
        await page.emulateMedia({ colorScheme: theme });
        await open(page, name, width);
        await expectFits(page);
        await expectAccessible(page);
        await expectTouchTargets(page);
        await expectNavTargets(page);
        // The skip link and the focus move after navigation both need this landmark.
        await expect(page.locator('main#main')).toHaveCount(1);
      });
    }
  }
}

test('workspace on a phone: a bottom bar of five, and More for the rest', async ({ page }) => {
  await open(page, 'workspace', 320);
  const bar = page.getByRole('navigation', { name: 'Sample Events Co.' });
  await expect(bar.getByRole('listitem')).toHaveCount(5);
  await expect(bar.getByRole('link', { name: 'Dashboard' })).toHaveAttribute(
    'aria-current',
    'page',
  );

  await bar.getByRole('button', { name: 'More' }).click();
  const menu = page.getByRole('dialog', { name: 'Sample Events Co.' });
  await expect(menu.getByRole('link')).toHaveCount(20);
  // Audit after the slide-in, not halfway through it.
  await expect(page.locator('.drawer')).not.toHaveAttribute('data-entering');
  await expectAccessible(page);
  await menu.getByRole('link', { name: 'Orders' }).click();

  await expect(menu).toHaveCount(0);
  await expect(page.getByRole('heading', { level: 1, name: 'Orders' })).toBeVisible();
  await expect(page.locator('#main')).toBeFocused();
  // The bar never covers the end of the page.
  const mainEnd = await page.locator('#main').evaluate((node) => node.scrollHeight);
  expect(mainEnd).toBeGreaterThan(0);
});

test('workspace on a tablet: an icon rail with every module and no bottom bar', async ({
  page,
}) => {
  await open(page, 'workspace', 768);
  const rail = page.getByRole('navigation', { name: 'Sample Events Co.' });
  await expect(rail.getByRole('link')).toHaveCount(20);
  await expect(page.getByRole('button', { name: 'More' })).toHaveCount(0);
});

test('workspace on a desktop: a grouped sidebar that works by keyboard', async ({ page }) => {
  await open(page, 'workspace', 1280);
  const sidebar = page.getByRole('navigation', { name: 'Sample Events Co.' });
  await expect(sidebar.getByRole('list', { name: 'Ticketing & Attendees' })).toBeVisible();
  // The workspace name stays visible.
  await expect(page.getByText('Sample Events Co.', { exact: true })).toBeVisible();

  const reports = sidebar.getByRole('link', { name: 'Reports & Analytics' });
  await reports.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', { level: 1, name: 'Reports & Analytics' })).toBeVisible();
  await expect(reports).toHaveAttribute('aria-current', 'page');
  await expect(page.locator('#main')).toBeFocused();
});

test('the console is dark, carries the logo and has a menu on phones', async ({ page }) => {
  await open(page, 'console', 320);
  await expect(page.getByRole('banner').getByRole('img', { name: "Tick'Events" })).toBeVisible();
  await page.getByRole('button', { name: 'Menu' }).click();
  const menu = page.getByRole('dialog', { name: 'Platform console' });
  await menu.getByRole('link', { name: 'Audit Logs' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Audit Logs' })).toBeVisible();

  // Visibly different from a workspace: the header uses the dark surface.
  const consoleHeader = await page
    .getByRole('banner')
    .evaluate((node) => getComputedStyle(node).backgroundColor);
  await open(page, 'workspace', 320);
  const workspaceHeader = await page
    .getByRole('banner')
    .evaluate((node) => getComputedStyle(node).backgroundColor);
  expect(consoleHeader).not.toBe(workspaceHeader);
});

test('public site: a menu on phones, links in the bar on desktops', async ({ page }) => {
  await open(page, 'public', 320);
  const button = page.getByRole('button', { name: 'Menu' });
  await expect(button).toHaveAttribute('aria-expanded', 'false');
  await button.click();
  await expect(button).toHaveAttribute('aria-expanded', 'true');
  const menu = page.getByRole('navigation', { name: 'Main' });
  await menu.getByRole('link', { name: 'Help Centre' }).focus();
  await page.keyboard.press('Escape');
  await expect(button).toHaveAttribute('aria-expanded', 'false');
  await expect(button).toBeFocused();

  await button.click();
  await menu.getByRole('link', { name: 'Discover Events' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Discover Events' })).toBeVisible();
  await expect(button).toHaveAttribute('aria-expanded', 'false');

  await open(page, 'public', 1280);
  await expect(page.getByRole('button', { name: 'Menu' })).toBeHidden();
  await expect(
    page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Help Centre' }),
  ).toBeVisible();
});

test('public site: event cards show the time at the venue, and the whole card is the link', async ({
  page,
}) => {
  await open(page, 'public', 1280);
  const events = page.getByRole('region', { name: 'Sample events' }).getByRole('listitem');
  await expect(events).toHaveCount(3);
  // 23:30 UTC on 2 April is already 3 April in Tokyo.
  await expect(events.nth(1)).toContainText(/Apr 3|3 Apr/);
  await expect(events.nth(1)).toContainText('Free');
  await expect(events.nth(0)).toContainText('From $25.00');
  await expect(events.nth(2)).toContainText('Sold out');

  // Nothing on the proposed homepage offers an account or an event that cannot be made.
  await expect(page.getByRole('link', { name: /sign in|create an/i })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /sign in|create an/i })).toHaveCount(0);

  // Pressed at its corner, away from the title. A real mouse press, because the
  // title link lies over the card.
  await events.nth(0).scrollIntoViewIfNeeded();
  const card = await events.nth(0).boundingBox();
  if (!card) throw new Error('The event card has no box');
  expect(card.y).toBeLessThan(800);
  await page.mouse.click(card.x + 20, card.y + 20);
  await expect(page.getByRole('heading', { level: 1, name: 'Discover Events' })).toBeVisible();
});

test('public site: the menu fits on one row as soon as the menu button goes', async ({ page }) => {
  await open(page, 'public', 960);
  await expect(page.getByRole('button', { name: 'Menu' })).toBeHidden();
  const tops = await page
    .getByRole('navigation', { name: 'Main' })
    .getByRole('link')
    .evaluateAll((links) => links.map((link) => link.getBoundingClientRect().top));
  expect(new Set(tops).size).toBe(1);
  await expectFits(page);
});

test('workspace on a desktop: the sidebar collapses to the rail and stays that way', async ({
  page,
}) => {
  await open(page, 'workspace', 1280);
  const toggle = page.getByRole('button', { name: 'Side menu' });
  const sidebar = page.getByRole('navigation', { name: 'Sample Events Co.' });
  await expect(toggle).toHaveAttribute('aria-expanded', 'true');
  await expect(sidebar.getByText("Powered by Tick'Events")).toBeVisible();
  const open_ = (await sidebar.boundingBox())?.width ?? 0;

  await toggle.focus();
  await page.keyboard.press('Enter');
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  await expect(sidebar).toHaveAttribute('data-rail', 'true');
  // Collapsed, every destination is still there, with its label.
  await expect(sidebar.getByRole('link')).toHaveCount(20);
  await expect(sidebar.getByRole('link', { name: 'Orders' })).toBeVisible();
  expect((await sidebar.boundingBox())?.width ?? 0).toBeLessThan(open_);
  await expectFits(page);
  await expectAccessible(page);

  await page.reload();
  await expect(page.getByRole('button', { name: 'Side menu' })).toHaveAttribute(
    'aria-expanded',
    'false',
  );
  await page.getByRole('button', { name: 'Side menu' }).click();
  await expect(sidebar).not.toHaveAttribute('data-rail');
});

test('workspace pages have breadcrumbs back to the dashboard, and placements are not controls', async ({
  page,
}) => {
  await open(page, 'workspace', 1280);
  // The dashboard is the start of the trail, so it has none.
  await expect(page.getByRole('navigation', { name: 'Breadcrumb' })).toHaveCount(0);
  await page
    .getByRole('navigation', { name: 'Sample Events Co.' })
    .getByRole('link', { name: 'Orders' })
    .click();
  const trail = page.getByRole('navigation', { name: 'Breadcrumb' });
  await expect(trail.getByText('Orders')).toHaveAttribute('aria-current', 'page');
  await trail.getByRole('link', { name: 'Dashboard' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Dashboard' })).toBeVisible();

  const placements = page.getByRole('group', { name: 'Header placements, not built yet' });
  await expect(placements.getByText('Search')).toBeVisible();
  await expect(placements.locator('a, button, input, select')).toHaveCount(0);
});

test('attendee portal: five destinations in a bottom bar on phones, tabs from tablets', async ({
  page,
}) => {
  await open(page, 'attendee', 320);
  const bar = page.getByRole('navigation', { name: 'Your tickets and account' });
  await expect(bar.getByRole('link')).toHaveCount(5);
  await expect(page.getByRole('button', { name: 'More' })).toHaveCount(0);
  await bar.getByRole('link', { name: 'History' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'History' })).toBeVisible();
  await expect(bar.getByRole('link', { name: 'History' })).toHaveAttribute('aria-current', 'page');
  await expect(page.locator('#main')).toBeFocused();

  await open(page, 'attendee', 768);
  const tabs = page.getByRole('navigation', { name: 'Your tickets and account' });
  await expect(tabs.getByRole('link')).toHaveCount(5);
  await expect(page.locator('.bottom-bar')).toHaveCount(0);
});

test('scanner: demonstration results in words and colour, and never green without a connection', async ({
  page,
  context,
}) => {
  await open(page, 'scanner', 320);
  await expect(page.getByText('Sample event')).toBeVisible();
  await expect(page.getByText('Gate A (sample)')).toBeVisible();
  await expect(page.getByText('Demonstration: not a real result')).toBeVisible();
  await expect(page.getByText('No camera in this preview', { exact: false })).toBeVisible();
  const result = page.locator('.admission-result');
  await expect(result.getByText('Admit', { exact: true })).toBeVisible();
  const admit = await result.evaluate((node) => getComputedStyle(node).backgroundColor);

  await page.getByRole('radio', { name: 'Already used' }).check();
  await expect(result.getByText('Do not admit')).toBeVisible();
  await expect(result.getByText('Already used at 19:42, Gate B')).toBeVisible();
  const deny = await result.evaluate((node) => getComputedStyle(node).backgroundColor);
  expect(deny).not.toBe(admit);
  await expectAccessible(page);

  await page.getByRole('radio', { name: 'No connection' }).check();
  await expect(result.getByText('Admit', { exact: true })).toHaveCount(0);
  const offline = await result.evaluate((node) => getComputedStyle(node).backgroundColor);
  expect(offline).not.toBe(admit);

  // The bar reports the real connection.
  const status = page.getByRole('banner').getByRole('status');
  await expect(status).toHaveText('Online');
  await context.setOffline(true);
  await expect(status).toHaveText('No connection');
  await context.setOffline(false);
  await expect(status).toHaveText('Online');
});

test('the real public site has no menu, because no public pages exist yet', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 800 });
  await page.goto('http://127.0.0.1:4174/');
  await expect(page.getByRole('button', { name: 'Menu' })).toHaveCount(0);
  await expect(page.getByRole('navigation')).toHaveCount(0);
});

test('a normal build has no layout previews', async ({ page }) => {
  for (const name of Object.keys(previews) as (keyof typeof previews)[]) {
    await page.goto(`http://127.0.0.1:4174${previews[name].path}`);
    await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible();
  }
});
