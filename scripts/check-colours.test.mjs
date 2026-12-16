import assert from 'node:assert/strict';
import { test } from 'node:test';

import { findRawColours } from './check-colours.mjs';

test('finds raw colours in CSS values', () => {
  const css = `
    .a { color: #fff; }
    .b { background: rgb(0 0 0); }
    .c { border-color: white; }
    .e { border-color: var(--x, orange); }
    .d { box-shadow: 0 0 2px oklch(50% 0.1 30); }
  `;
  assert.equal(findRawColours(css, 'css').length, 5);
});

test('allows tokens, selectors, comments and colour keywords', () => {
  const css = `
    /* #39271e is the brown in tokens.css */
    #root a:hover { color: var(--color-link); }
    .a { background: transparent; border-color: currentColor; }
    .b { font-family: 'Outfit Variable'; }
    .c { --color-brand-pink: var(--brand-pink); border-color: var(--brand-orange); }
  `;
  assert.deepEqual(findRawColours(css, 'css'), []);
});

test('finds raw colours in TypeScript strings and Tailwind arbitrary values', () => {
  const ts = `
    const a = <p className="text-[#ff0000]" />;
    const b = { fill: 'rgba(0, 0, 0, 0.5)' };
    const c = \`bg-[#abc]\`;
  `;
  assert.equal(findRawColours(ts, 'ts').length, 3);
});

test('allows token classes and ordinary strings', () => {
  const ts = `
    const a = <p className="bg-surface text-text-muted" />;
    const b = '#main';
    const c = 'stroke="currentColor"';
  `;
  assert.deepEqual(findRawColours(ts, 'ts'), []);
});
