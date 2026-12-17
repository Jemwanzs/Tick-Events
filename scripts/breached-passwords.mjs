// Makes the list of breached passwords that registration refuses (D-129).
//   node scripts/breached-passwords.mjs <list.txt> [more lists]
//
// The lists come from SecLists (MIT), folder Passwords/Common-Credentials. The
// result holds fingerprints only: the first 8 bytes of each SHA-256, sorted.
// Keep the rules equal to `is_breached` in crates/accounts/src/password.rs.
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';

const MINIMUM = 12;
const output = path.resolve(
  import.meta.dirname,
  '..',
  'backend/crates/accounts/src/breached-passwords.bin',
);

const lists = process.argv.slice(2);
if (lists.length === 0) {
  console.error('Usage: node scripts/breached-passwords.mjs <list.txt> [more lists]');
  process.exit(1);
}

const prints = new Map();
for (const list of lists) {
  for (const line of readFileSync(list, 'utf8').split(/\r?\n/)) {
    const password = line.normalize('NFKC').toLowerCase();
    // Shorter ones are refused for their length already.
    if ([...password].length < MINIMUM) continue;
    const print = createHash('sha256').update(password).digest().subarray(0, 8);
    prints.set(print.toString('hex'), print);
  }
}
const sorted = [...prints.values()].sort(Buffer.compare);
writeFileSync(output, Buffer.concat(sorted));
console.log(`${sorted.length} breached passwords written.`);
