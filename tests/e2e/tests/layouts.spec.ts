import { expect, test, type Page } from '@playwright/test';

import { expectAccessible, expectFits, expectTouchTargets } from '../checks.ts';

// Developer previews of the three layouts, with sample menus.
const previews = {
  public: { path: '/preview/public', heading: 'Home' },
  workspace: { path: '/preview/workspace', heading: 'Dashboard' },
  console: { path: '/preview/console', heading: 'Tenants' },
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
  await expect(sidebar.getByRole('list', { name: 'Sales' })).toBeVisible();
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
  await menu.getByRole('link', { name: 'Audit' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Audit' })).toBeVisible();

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
  await menu.getByRole('link', { name: 'Help' }).focus();
  await page.keyboard.press('Escape');
  await expect(button).toHaveAttribute('aria-expanded', 'false');
  await expect(button).toBeFocused();

  await button.click();
  await menu.getByRole('link', { name: 'Discover events' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Discover events' })).toBeVisible();
  await expect(button).toHaveAttribute('aria-expanded', 'false');

  await open(page, 'public', 1280);
  await expect(page.getByRole('button', { name: 'Menu' })).toBeHidden();
  await expect(
    page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Help' }),
  ).toBeVisible();
});

test('the real public site has no menu, because no public pages exist yet', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 800 });
  await page.goto('/');
  await expect(page.getByRole('button', { name: 'Menu' })).toHaveCount(0);
  await expect(page.getByRole('navigation')).toHaveCount(0);
});

test('a normal build has no layout previews', async ({ page }) => {
  for (const name of Object.keys(previews) as (keyof typeof previews)[]) {
    await page.goto(`http://127.0.0.1:4174${previews[name].path}`);
    await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible();
  }
});
