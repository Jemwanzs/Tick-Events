import assert from 'node:assert/strict';
import { test } from 'node:test';

import { findMarketValues } from './check-market.mjs';

test('finds the currency, calling code and timezone in code', () => {
  const code = [
    "const currency = 'KES';",
    "const prefix = '+254';",
    "const zone = 'Africa/Nairobi';",
    "const other = 'USD';",
  ].join('\n');
  assert.deepEqual(findMarketValues(code, 'apps/web/src/x.ts'), [
    "line 1: const currency = 'KES';",
    "line 2: const prefix = '+254';",
    "line 3: const zone = 'Africa/Nairobi';",
  ]);
});

test('allows comments, Rust tests and the listed currency table line', () => {
  const rust = [
    '//! Amounts are minor units (cents for KES).',
    '    ("KES", 2),',
    'fn main() {}',
    '#[cfg(test)]',
    'mod tests { const C: &str = "KES"; }',
  ].join('\n');
  assert.deepEqual(findMarketValues(rust, 'backend/crates/core/src/money.rs'), []);
  // The same table line elsewhere is not allowed.
  assert.deepEqual(findMarketValues('    ("KES", 2),', 'backend/crates/other.rs'), [
    'line 1: ("KES", 2),',
  ]);
});

test('matches whole codes only', () => {
  assert.deepEqual(findMarketValues("const word = 'KESTREL';", 'a.ts'), []);
});
