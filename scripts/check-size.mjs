// Fails if the JavaScript that the first page loads exceeds the budget
// (P02-A7 in docs/07-development/PHASE_02_PLAN.md). Run after npm run build.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { gzipSync } from 'node:zlib';

const budgetKb = 150;
const dist = path.resolve(import.meta.dirname, '..', 'apps', 'web', 'dist');
const html = readFileSync(path.join(dist, 'index.html'), 'utf8');

// The entry script and every module the browser is told to preload with it.
const files = new Set(
  [...html.matchAll(/<(?:script|link)\b[^>]*\b(?:src|href)="\/([^"]+\.js)"/g)].map(
    (match) => match[1],
  ),
);
if (files.size === 0) {
  console.error('No scripts found in dist/index.html. Run npm run build first.');
  process.exit(1);
}
let bytes = 0;
for (const file of files) {
  bytes += gzipSync(readFileSync(path.join(dist, file)), { level: 9 }).length;
}
const kb = bytes / 1024;
const summary = `First-load JavaScript: ${kb.toFixed(1)} KB compressed in ${String(files.size)} files; budget ${String(budgetKb)} KB.`;
if (kb > budgetKb) {
  console.error(summary);
  process.exit(1);
}
console.log(summary);
