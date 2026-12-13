// Fails if a normal build carries the developer pages' text (GAP-024). Those
// pages, and the catalogue that only they import, are left out of normal
// builds; this proves it. Run after npm run build without WEB_DIAGNOSTICS.
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..', 'apps', 'web');
// A build folder can be named, to check another build: node scripts/check-developer-text.mjs .local/web-diagnostics
const assets = path.join(path.resolve(process.argv[2] ?? path.join(root, 'dist')), 'assets');
const read = (file) =>
  JSON.parse(readFileSync(path.join(root, 'src', 'shared', 'i18n', file), 'utf8'));
const shared = new Set(Object.values(read('en.json')));

// Distinctive messages only: short ones such as "Cancel" also appear in the main catalogue.
const developer = Object.entries(read('en.developer.json')).filter(
  ([, text]) => text.length >= 20 && !shared.has(text),
);

const scripts = readdirSync(assets).filter((file) => file.endsWith('.js'));
if (scripts.length === 0) {
  console.error('No scripts in apps/web/dist/assets. Run npm run build first.');
  process.exit(1);
}
const found = [];
for (const file of scripts) {
  const code = readFileSync(path.join(assets, file), 'utf8');
  for (const [id, text] of developer) {
    if (code.includes(JSON.stringify(text).slice(1, -1))) found.push(`${file}: ${id}`);
  }
}
if (found.length > 0) {
  console.error(`The build carries developer text:\n${found.join('\n')}`);
  console.error(
    'Was it built with WEB_DIAGNOSTICS=true, or does a public page import shared/i18n/developer?',
  );
  process.exit(1);
}
console.log(
  `No developer text in ${String(scripts.length)} scripts (${String(developer.length)} messages checked).`,
);
