/* global createImageBitmap, document, Image -- part of this file runs in a browser */
// Makes the web images from the approved logo files in assets/brand/logo. Run it
// after a master changes, and commit the result. It only crops, scales and places
// the artwork on a plain background; it never redraws it.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';

import { chromium } from '@playwright/test';

const root = path.resolve(import.meta.dirname, '..');
const masters = path.join(root, 'assets', 'brand', 'logo');
const icons = path.join('apps', 'web', 'public', 'icons');

// `crop` is [left, top, width, height] in the master and removes empty margin.
// `fill` is the share of the image that the artwork covers.
const symbol = { master: 'tickevents-symbol.png', crop: [96, 94, 1062, 1062] };
const tile = { ...symbol, background: '#2a1c15' };
const images = [
  {
    master: 'tickevents-logo-on-dark.png',
    crop: [130, 85, 1980, 565],
    file: path.join('apps', 'web', 'src', 'assets', 'logo-on-dark.webp'),
    width: 504,
    height: 144,
    fill: 1,
  },
  ...[32, 192].map((size) => ({
    ...symbol,
    file: path.join(icons, `favicon-${size}.png`),
    width: size,
    height: size,
    fill: 1,
  })),
  // Phones cut the corners off app icons, but always keep the central 80%.
  ...[180, 192, 512].map((size) => ({
    ...tile,
    file: path.join(icons, `app-icon-${size}.png`),
    width: size,
    height: size,
    fill: 0.62,
  })),
];

const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  for (const { master, file, ...options } of images) {
    const type = file.endsWith('.webp') ? 'image/webp' : 'image/png';
    const source = readFileSync(path.join(masters, master)).toString('base64');
    const result = await page.evaluate(
      async ({ source, type, crop, width, height, fill, background }) => {
        const image = new Image();
        image.src = `data:image/png;base64,${source}`;
        await image.decode();
        const [left, top, cropWidth, cropHeight] = crop;
        const bitmap = await createImageBitmap(image, left, top, cropWidth, cropHeight, {
          resizeWidth: Math.round(width * fill),
          resizeHeight: Math.round(height * fill),
          resizeQuality: 'high',
        });
        const canvas = Object.assign(document.createElement('canvas'), { width, height });
        const context = canvas.getContext('2d');
        if (background) {
          context.fillStyle = background;
          context.fillRect(0, 0, width, height);
        }
        context.drawImage(bitmap, (width - bitmap.width) / 2, (height - bitmap.height) / 2);
        return canvas.toDataURL(type, 0.82).split(',')[1];
      },
      { source, type, ...options },
    );
    const output = path.join(root, file);
    mkdirSync(path.dirname(output), { recursive: true });
    const bytes = Buffer.from(result, 'base64');
    writeFileSync(output, bytes);
    console.log(`${file} ${(bytes.length / 1024).toFixed(1)} KB`);
  }
} finally {
  await browser.close();
}
