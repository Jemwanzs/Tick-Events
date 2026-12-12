// Draws the PNG app icons from the SVG master in assets/brand. Run it after the
// master changes, and commit the result.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';

import { chromium } from '@playwright/test';

const root = path.resolve(import.meta.dirname, '..');
const master = path.join(root, 'assets', 'brand', 'provisional', 'tickevents-app-icon.svg');
const output = path.join(root, 'apps', 'web', 'public', 'icons');
const svg = `data:image/svg+xml;base64,${readFileSync(master).toString('base64')}`;

mkdirSync(output, { recursive: true });
const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  for (const size of [180, 192, 512]) {
    await page.setViewportSize({ width: size, height: size });
    await page.setContent(
      `<style>body{margin:0}img{display:block}</style><img src="${svg}" width="${size}" height="${size}">`,
    );
    await page.locator('img').evaluate((image) => image.decode());
    const file = path.join(output, `app-icon-${size}.png`);
    writeFileSync(file, await page.screenshot());
    console.log(path.relative(root, file));
  }
} finally {
  await browser.close();
}
