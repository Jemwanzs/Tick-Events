import { cleanup, render, screen } from '@testing-library/react';
import decodeQR from 'qr/decode.js';
import { afterEach, expect, test } from 'vitest';

import { appAddress } from './app-address';
import { QrCode } from './qr-code';

afterEach(cleanup);

/** Pixels for each square, as in a photo. */
const SCALE = 4;

/** Paints what the page draws, as a camera would see it. */
function photo(drawing: Element) {
  const size = Number(drawing.getAttribute('viewBox')?.split(' ')[2]) * SCALE;
  const data = new Uint8Array(size * size * 4).fill(255);
  const path = drawing.querySelector('path')?.getAttribute('d') ?? '';
  for (const [, x, y] of path.matchAll(/M(\d+) (\d+)h1v1h-1z/g)) {
    for (let row = 0; row < SCALE; row += 1) {
      for (let column = 0; column < SCALE; column += 1) {
        const pixel = (Number(y) * SCALE + row) * size + Number(x) * SCALE + column;
        data.fill(0, pixel * 4, pixel * 4 + 3);
      }
    }
  }
  return { width: size, height: size, data };
}

test.each(['a@example.org', `${'long'.repeat(40)}@example.org`])(
  'a scanner reads the address for the app: %s',
  (email) => {
    const address = appAddress(email, 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567');
    render(<QrCode value={address} label="QR" />);
    expect(decodeQR(photo(screen.getByRole('img')))).toBe(address);
  },
);
