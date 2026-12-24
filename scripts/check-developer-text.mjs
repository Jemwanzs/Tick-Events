// Fails if a normal build carries the text of pages that are left out of it: the
// developer pages (GAP-024), and the account, workspace and console pages until the API is hosted (P03-A6).
// Only those pages import these catalogues, so their absence proves that the pages
// are absent too. Run after npm run build without WEB_DIAGNOSTICS or WEB_ACCOUNTS.
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..', 'apps', 'web');
// A build folder can be named, to check another build: node scripts/check-developer-text.mjs .local/web-diagnostics
const assets = path.join(path.resolve(process.argv[2] ?? path.join(root, 'dist')), 'assets');
const read = (file) =>
  JSON.parse(readFileSync(path.join(root, 'src', 'shared', 'i18n', file), 'utf8'));
const shared = new Set(Object.values(read('en.json')));

// Distinctive messages only: short ones such as "Cancel" also appear in the main catalogue.
const leftOut = ['en.developer.json', 'en.account.json', 'en.workspace.json', 'en.console.json']
  .flatMap((file) => Object.entries(read(file)))
  .filter(([, text]) => text.length >= 20 && !shared.has(text));

const scripts = readdirSync(assets).filter((file) => file.endsWith('.js'));
if (scripts.length === 0) {
  console.error('No scripts in apps/web/dist/assets. Run npm run build first.');
  process.exit(1);
}
const found = [];
for (const file of scripts) {
  const code = readFileSync(path.join(assets, file), 'utf8');
  for (const [id, text] of leftOut) {
    if (code.includes(JSON.stringify(text).slice(1, -1))) found.push(`${file}: ${id}`);
  }
}
if (found.length > 0) {
  console.error(`The build carries text of pages that it should not have:\n${found.join('\n')}`);
  console.error(
    'Was it built with WEB_DIAGNOSTICS or WEB_ACCOUNTS, or does a public page import one of those catalogues?',
  );
  process.exit(1);
}
console.log(
  `No text of left-out pages in ${String(scripts.length)} scripts (${String(leftOut.length)} messages checked).`,
);
