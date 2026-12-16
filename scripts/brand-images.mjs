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
// `fill` is the largest share of the frame's width or height the artwork may cover;
// it keeps its own proportions.
const symbol = { master: 'tickevents-symbol.png', crop: [96, 94, 1062, 1062] };
const logo = { master: 'tickevents-logo-on-dark.png', crop: [130, 85, 1980, 565] };
// Midnight Black from the brand palette (--brand-midnight in tokens.css).
const midnight = '#101014';
const tile = { ...symbol, background: midnight };
const faviconSizes = [16, 32, 48];
const images = [
  {
    ...logo,
    file: path.join('apps', 'web', 'src', 'assets', 'logo-on-dark.webp'),
    width: 504,
    height: 144,
    fill: 1,
  },
  ...[...faviconSizes, 192].map((size) => ({
    ...symbol,
    file: path.join(icons, `favicon-${size}.png`),
    width: size,
    height: size,
    fill: 1,
  })),
  // Home-screen icons on a dark square, so the artwork's glow reads as intended.
  ...[180, 192, 512].map((size) => ({
    ...tile,
    file: path.join(icons, `app-icon-${size}.png`),
    width: size,
    height: size,
    fill: 0.8,
  })),
  // Android crops maskable icons to a circle 80% wide; the artwork stays inside it.
  {
    ...tile,
    file: path.join(icons, 'app-icon-maskable-512.png'),
    width: 512,
    height: 512,
    fill: 0.56,
  },
  // Link previews. Not referenced by any page until public pages have a domain (P07).
  {
    ...logo,
    background: midnight,
    file: path.join('apps', 'web', 'public', 'social', 'tickevents-social-1200x630.png'),
    width: 1200,
    height: 630,
    fill: 0.8,
  },
];

/** An ICO file holding PNG images, which every current browser reads. */
function ico(pngs) {
  const header = Buffer.alloc(6 + 16 * pngs.length);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(pngs.length, 4);
  let offset = header.length;
  pngs.forEach(({ size, bytes }, index) => {
    const entry = 6 + 16 * index;
    header.writeUInt8(size >= 256 ? 0 : size, entry);
    header.writeUInt8(size >= 256 ? 0 : size, entry + 1);
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(bytes.length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += bytes.length;
  });
  return Buffer.concat([header, ...pngs.map(({ bytes }) => bytes)]);
}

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
        // Keep the artwork's proportions: never stretch it to the frame.
        const scale = Math.min((width * fill) / cropWidth, (height * fill) / cropHeight);
        const bitmap = await createImageBitmap(image, left, top, cropWidth, cropHeight, {
          resizeWidth: Math.round(cropWidth * scale),
          resizeHeight: Math.round(cropHeight * scale),
          resizeQuality: 'high',
        });
        const canvas = Object.assign(document.createElement('canvas'), { width, height });
        const context = canvas.getContext('2d');
        if (background) {
          context.fillStyle = background;
          context.fillRect(0, 0, width, height);
        }
        context.drawImage(
          bitmap,
          Math.round((width - bitmap.width) / 2),
          Math.round((height - bitmap.height) / 2),
        );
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
  const favicon = ico(
    faviconSizes.map((size) => ({
      size,
      bytes: readFileSync(path.join(root, icons, `favicon-${size}.png`)),
    })),
  );
  writeFileSync(path.join(root, 'apps', 'web', 'public', 'favicon.ico'), favicon);
  console.log(`apps/web/public/favicon.ico ${(favicon.length / 1024).toFixed(1)} KB`);
} finally {
  await browser.close();
}
