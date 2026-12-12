// Fails if an npm package has a licence that the dependency policy does not accept.
// The policy is docs/07-development/DEPENDENCY_POLICY.md.
import { readFileSync } from 'node:fs';
import path from 'node:path';

const accepted = new Set([
  ...['0BSD', 'Apache-2.0', 'BSD-2-Clause', 'BSD-3-Clause', 'BlueOak-1.0.0', 'ISC', 'MIT'],
  ...['MIT-0', 'OFL-1.1', 'Unlicense', 'Zlib'],
]);
// Reviewed exceptions. Development tools only: nothing here reaches users.
const developmentOnly = new Map([
  ['MPL-2.0', /^(@axe-core\/|axe-core$|lightningcss)/],
  ['CC-BY-4.0', /^caniuse-lite$/],
  ['CC0-1.0', /^mdn-data$/],
  ['Python-2.0', /^argparse$/],
]);

const lockfile = path.resolve(import.meta.dirname, '..', 'package-lock.json');
const { packages } = JSON.parse(readFileSync(lockfile, 'utf8'));
const problems = [];
let checked = 0;
for (const [location, entry] of Object.entries(packages)) {
  if (!location.includes('node_modules/') || entry.link) continue;
  checked += 1;
  const name = location.split('node_modules/').at(-1);
  const license = entry.license ?? 'none stated';
  const choices = license.replace(/[()]/g, '').split(' OR ');
  const ok =
    choices.some((choice) => choice.split(' AND ').every((part) => accepted.has(part))) ||
    (entry.dev === true && developmentOnly.get(license)?.test(name));
  if (!ok) problems.push(`${name}@${entry.version}: ${license}`);
}
if (problems.length > 0) {
  console.error(`Licences that need review:\n  ${problems.join('\n  ')}`);
  process.exit(1);
}
console.log(`${checked} npm package licences accepted.`);
