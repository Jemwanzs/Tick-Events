// Makes the list of breached passwords that registration refuses (D-129).
//   node scripts/breached-passwords.mjs <list.txt> [more lists] [--from=<n> <list.txt> ...]
//
// A list counts passwords from the shortest allowed length, or from --from=<n>
// characters for the lists after it. The current list (D-288) is made with
//   node scripts/breached-passwords.mjs Pwdb_top-1000000.txt \
//     xato-net-10-million-passwords-1000000.txt 100k-most-used-passwords-NCSC.txt \
//     --from=15 xato-net-10-million-passwords.txt
// so the most common million count from 8 characters, and the long tail of ten
// million keeps the long passwords it held before the minimum fell to 8.
//
// The lists come from SecLists (MIT), folder Passwords/Common-Credentials. The
// result holds fingerprints only: the first 8 bytes of each SHA-256, sorted.
// Keep the rules equal to `is_breached` in crates/accounts/src/password.rs.
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';

const MINIMUM = 8;
const output = path.resolve(
  import.meta.dirname,
  '..',
  'backend/crates/accounts/src/breached-passwords.bin',
);

const lists = [];
let from = MINIMUM;
for (const argument of process.argv.slice(2)) {
  const switched = /^--from=(\d+)$/.exec(argument);
  if (switched) from = Math.max(MINIMUM, Number(switched[1]));
  else lists.push({ list: argument, from });
}
if (lists.length === 0) {
  console.error(
    'Usage: node scripts/breached-passwords.mjs <list.txt> [more lists] [--from=<n> <list.txt> ...]',
  );
  process.exit(1);
}

const prints = new Map();
for (const { list, from } of lists) {
  for (const line of readFileSync(list, 'utf8').split(/\r?\n/)) {
    const password = line.normalize('NFKC').toLowerCase();
    // Shorter ones are refused for their length already.
    if ([...password].length < from) continue;
    const print = createHash('sha256').update(password).digest().subarray(0, 8);
    prints.set(print.toString('hex'), print);
  }
}
const sorted = [...prints.values()].sort(Buffer.compare);
writeFileSync(output, Buffer.concat(sorted));
console.log(`${sorted.length} breached passwords written.`);
