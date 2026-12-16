import { readFileSync } from 'node:fs';

import { expect, test } from 'vitest';

// Recalculates WCAG contrast from the real token file, so that a colour change
// cannot quietly make text unreadable.
const css = readFileSync('src/styles/tokens.css', 'utf8');
// A token is either light-dark(light, dark) or one colour for both themes.
const tokens = new Map(
  [
    ...css.matchAll(
      /--color-([\w-]+): (?:light-dark\((#[\da-f]{6}), (#[\da-f]{6})\)|(#[\da-f]{6}));/g,
    ),
  ].map(([, name = '', light, dark, both]) => [
    name,
    { light: light ?? both ?? '', dark: dark ?? both ?? '' },
  ]),
);

function luminance(hex: string): number {
  const [r = 0, g = 0, b = 0] = [1, 3, 5].map((start) => {
    const value = parseInt(hex.slice(start, start + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(one: string, two: string, theme: 'light' | 'dark'): number {
  const [a, b] = [one, two].map((name) => {
    const hex = tokens.get(name)?.[theme];
    if (!hex) throw new Error(`No token called ${name}`);
    return luminance(hex);
  }) as [number, number];
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

const text = ['text', 'text-muted', 'link', 'success', 'warning', 'error', 'info'];
const pairs = [
  ...text.flatMap((name) => [
    [name, 'bg', 4.5] as const,
    [name, 'surface', 4.5] as const,
    [name, 'surface-raised', 4.5] as const,
  ]),
  ['action-text', 'action-bg', 4.5] as const,
  ['action-text', 'action-hover', 4.5] as const,
  ['danger-text', 'danger-hover', 4.5] as const,
  ['danger-text', 'danger-bg', 4.5] as const,
  ['admit-text', 'admit-bg', 4.5] as const,
  ['deny-text', 'deny-bg', 4.5] as const,
  // Header links and the console's sidebar.
  ['header-focus', 'header', 4.5] as const,
  // Quiet and secondary buttons put link or text colour on a surface: covered above.
  // Filled buttons must also stand out from the page behind them.
  ...['border-input', 'focus', 'action-bg', 'admit-bg', 'deny-bg', 'chart'].flatMap((name) => [
    [name, 'bg', 3] as const,
    [name, 'surface', 3] as const,
    [name, 'surface-raised', 3] as const,
  ]),
];

test.each(pairs)('%s on %s reaches %s:1 in both themes', (one, two, minimum) => {
  expect(contrast(one, two, 'light')).toBeGreaterThanOrEqual(minimum);
  expect(contrast(one, two, 'dark')).toBeGreaterThanOrEqual(minimum);
});

test('every token the pairs name exists, in both themes', () => {
  for (const [name, { light, dark }] of tokens) {
    expect(light, name).toMatch(/^#[\da-f]{6}$/);
    expect(dark, name).toMatch(/^#[\da-f]{6}$/);
  }
  expect(tokens.size).toBeGreaterThanOrEqual(26);
});
