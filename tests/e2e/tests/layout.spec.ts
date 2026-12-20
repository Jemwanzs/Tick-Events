import { expect, test, type Locator } from '@playwright/test';

import { ApiProcess } from '../api-process.ts';
import { expectAccessible, expectFits, expectTouchTargets } from '../checks.ts';

const api = new ApiProcess();

test.beforeAll(() => api.start());
test.afterAll(() => api.stop());

// docs/08-quality-assurance/RESPONSIVE_TEST_MATRIX.md, plus a phone on its side.
const sizes = [
  [320, 568],
  [360, 740],
  [390, 844],
  [430, 932],
  [740, 360],
  [768, 1024],
  [1024, 768],
  [1280, 800],
  [1440, 900],
  [1920, 1080],
] as const;

for (const colorScheme of ['light', 'dark'] as const) {
  for (const [width, height] of sizes) {
    test(`fits and is accessible at ${String(width)}px in ${colorScheme} mode`, async ({
      page,
    }) => {
      const complaints: string[] = [];
      page.on('console', (message) => {
        if (message.type() === 'error') complaints.push(message.text());
      });
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height });
      for (const path of ['/', '/system-status', '/gallery', '/missing']) {
        await page.goto(path);
        await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
        if (path === '/') {
          await expect(page.getByRole('main').getByRole('listitem')).toHaveCount(3);
          await expect(page.getByRole('status')).toContainText('are connected');
        }
        if (path === '/system-status') await expect(page.getByRole('time')).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
        await expectFits(page);
        await expectTouchTargets(page);
        await expectAccessible(page);
      }
      // Includes anything that the content security policy refused.
      expect(complaints).toEqual([]);
    });
  }
}

test('text at twice the size still fits a narrow screen', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 568 });
  await page.goto('/');
  await expect(page.getByRole('main').getByRole('listitem')).toHaveCount(3);
  await page.evaluate(() => {
    document.documentElement.style.setProperty('font-size', '200%');
  });
  await expectFits(page);
});

test('loads Outfit from this site', async ({ page }) => {
  const elsewhere: string[] = [];
  page.on('request', (request) => {
    if (!request.url().startsWith('http://127.0.0.1:4173/')) elsewhere.push(request.url());
  });
  await page.goto('/');
  await page.evaluate(() => document.fonts.ready);
  const loaded = await page.evaluate(() =>
    [...document.fonts].some(
      (font) => font.family.includes('Outfit Variable') && font.status === 'loaded',
    ),
  );
  expect(loaded).toBe(true);
  expect(elsewhere).toEqual([]);
});

test('a chosen theme overrides the system and survives a reload', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/');
  const background = () =>
    page.evaluate(() => getComputedStyle(document.documentElement).backgroundColor);
  const theme = page.getByRole('combobox', { name: 'Theme' });
  const light = await background();

  await theme.selectOption('dark');
  const dark = await background();
  expect(dark).not.toBe(light);
  await expectAccessible(page);

  // Already applied when the document is parsed, before the app has started.
  await page.route('**/assets/*.js', (route) => route.abort());
  await page.reload();
  expect(await background()).toBe(dark);
  await page.unroute('**/assets/*.js');

  await page.reload();
  await expect(theme).toHaveValue('dark');
  await theme.selectOption('system');
  expect(await background()).toBe(light);
  await page.emulateMedia({ colorScheme: 'dark' });
  expect(await background()).toBe(dark);
});

test('works with a keyboard alone', async ({ page, browserName }) => {
  // Safari's Tab key skips links by default, on any site. There, focus links directly
  // and still check the order of the controls and what the Enter key does.
  const tabTo = async (target: Locator) => {
    if (browserName === 'webkit' && (await target.getAttribute('href')) !== null) {
      await target.focus();
    } else {
      await page.keyboard.press('Tab');
    }
    await expect(target).toBeFocused();
  };
  await page.goto('/');
  await expect(page.getByRole('main').getByRole('listitem')).toHaveCount(3);
  const skip = page.getByRole('link', { name: 'Skip to content' });
  await tabTo(skip);
  await expect(skip).toBeInViewport();
  await tabTo(page.getByRole('link', { name: "Tick'Events" }));
  const menu = page.getByRole('navigation', { name: 'Main' });
  await tabTo(menu.getByRole('link', { name: 'Sign in' }));
  await tabTo(menu.getByRole('link', { name: 'Create account' }));
  await tabTo(page.getByRole('combobox', { name: 'Theme' }));
  await tabTo(page.getByRole('link', { name: 'Connection details' }));
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', { name: 'System status' })).toBeVisible();
  await expect(page.getByRole('main')).toBeFocused();
});

test('a normal build has no connection details or gallery', async ({ page }) => {
  const requests: string[] = [];
  page.on('request', (request) => requests.push(new URL(request.url()).pathname));
  await page.goto('http://127.0.0.1:4174/');
  await expect(page.getByRole('heading', { name: 'Great experiences start here.' })).toBeVisible();
  await expect(page.getByText('PostgreSQL')).toHaveCount(0);
  await page.goto('http://127.0.0.1:4174/system-status');
  await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible();
  await page.goto('http://127.0.0.1:4174/gallery');
  await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible();
  expect(requests.filter((path) => path.startsWith('/api'))).toEqual([]);
});

test('logo, icons and manifest are served', async ({ page, request }) => {
  await page.goto('/');
  const logo = page.getByRole('img', { name: "Tick'Events" });
  await expect
    .poll(() => logo.evaluate((image) => (image as HTMLImageElement).naturalWidth))
    .toBeGreaterThan(0);
  const hrefs = await page
    .locator('link[rel="icon"], link[rel="apple-touch-icon"], link[rel="manifest"]')
    .evaluateAll((links) => links.map((link) => link.getAttribute('href') ?? 'missing'));
  expect(hrefs.length).toBeGreaterThanOrEqual(7);
  for (const href of [...hrefs, '/social/tickevents-social-1200x630.png']) {
    const response = await request.get(href);
    expect(response.ok(), href).toBe(true);
    expect(response.headers()['content-type'], href).not.toContain('text/html');
    if (!href.endsWith('.webmanifest')) continue;
    const manifest = (await response.json()) as { icons: { src: string; purpose?: string }[] };
    expect(manifest.icons.some((icon) => icon.purpose === 'maskable')).toBe(true);
    for (const icon of manifest.icons) {
      const image = await request.get(icon.src);
      expect(image.headers()['content-type'], icon.src).toBe('image/png');
    }
  }
});
