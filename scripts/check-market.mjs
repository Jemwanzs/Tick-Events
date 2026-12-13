// Fails if the first market's defaults appear in code: the Kenyan shilling,
// Kenya's calling code or Nairobi's timezone. Markets are configuration
// (docs/04-architecture/GLOBALIZATION.md). Tests, seed data, comments and
// documentation may name them.
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const terms = [/\bKES\b/, /\+254/, /Africa\/Nairobi/];

/**
 * Lines that name a market value because they describe currencies or zones in
 * general, not because they choose one. Each needs a reason.
 */
const allowed = [
  {
    file: 'backend/crates/core/src/money.rs',
    line: /^\s*\("KES", 2\),$/,
    reason: 'ISO 4217 table: how to count each currency, not which one to use',
  },
];

const comment = /^\s*(?:\/\/|\/\*|\*|--|#)/;

/** Problems in one file's text. Exported for the tests. */
export function findMarketValues(text, file) {
  const problems = [];
  const lines = text.split('\n');
  for (const [index, line] of lines.entries()) {
    // Rust unit tests sit at the end of a file, after this attribute.
    if (file.endsWith('.rs') && line.trim() === '#[cfg(test)]') break;
    if (comment.test(line)) continue;
    if (!terms.some((term) => term.test(line))) continue;
    if (allowed.some((rule) => file === rule.file && rule.line.test(line))) continue;
    problems.push(`line ${String(index + 1)}: ${line.trim().slice(0, 100)}`);
  }
  return problems;
}

const sources = /\.(ts|tsx|js|mjs|rs|sql|html|css|json|toml|yml|yaml)$/;
const tests = /(\.test\.[jt]sx?|\.spec\.[jt]s|_test\.rs)$/;
const skippedDirectories = new Set(['node_modules', 'target', 'dist', 'tests', 'seeds']);

function* sourceFiles(directory) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const full = path.join(directory, entry.name);
    if (entry.isDirectory()) {
      if (!skippedDirectories.has(entry.name)) yield* sourceFiles(full);
    } else if (sources.test(entry.name) && !tests.test(entry.name)) {
      yield full;
    }
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = path.resolve(import.meta.dirname, '..');
  const scanned = [
    'apps/web/src',
    'apps/web/public',
    'apps/web/index.html',
    'backend/crates',
    'backend/migrations',
  ];
  const failures = [];
  let checked = 0;
  for (const place of scanned) {
    const full = path.join(root, place);
    const files = place.endsWith('.html') ? [full] : sourceFiles(full);
    for (const file of files) {
      checked += 1;
      const relative = path.relative(root, file).split(path.sep).join('/');
      for (const problem of findMarketValues(readFileSync(file, 'utf8'), relative)) {
        failures.push(`${relative} ${problem}`);
      }
    }
  }
  if (failures.length > 0) {
    console.error(`Market defaults in code:\n  ${failures.join('\n  ')}`);
    console.error('Read them from market configuration instead (GLOBALIZATION.md).');
    process.exit(1);
  }
  console.log(`No hardcoded market values in ${String(checked)} source files.`);
}
