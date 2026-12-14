// Fails if a raw colour appears in the web app outside the token file, including
// Tailwind arbitrary values such as text-[#ff0000]. Colours come from
// apps/web/src/styles/tokens.css (docs/03-brand-and-design/DESIGN_TOKENS.md).
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const hex = /#(?:[0-9a-f]{8}|[0-9a-f]{6}|[0-9a-f]{3,4})\b/i;
const colourFunction = /\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(/i;
// Named colours, checked only in properties that take a colour.
const named =
  /\b(?:white|black|red|green|blue|yellow|orange|purple|pink|brown|gr[ae]y|silver|maroon|navy|teal|olive|lime|aqua|fuchsia|cyan|magenta|gold|beige|ivory|tan|coral|salmon|crimson|indigo|violet)\b/i;
const colourProperty = /colou?r|background|border|outline|fill|stroke|shadow|caret|accent/i;

/** Problems in one file's text. Exported for the tests. */
export function findRawColours(text, kind) {
  const problems = [];
  const lineOf = (index) => text.slice(0, index).split('\n').length;
  if (kind === 'css') {
    const code = text.replace(/\/\*[\s\S]*?\*\//g, (comment) => comment.replace(/[^\n]/g, ' '));
    for (const match of code.matchAll(/([\w-]+)\s*:\s*([^;{}]+)[;}]/g)) {
      const [, property, value] = match;
      // A token reference such as var(--brand-pink) is not a named colour.
      const withoutTokens = value.replace(/var\(\s*--[\w-]+/g, 'var(');
      if (
        hex.test(value) ||
        colourFunction.test(value) ||
        (colourProperty.test(property) && named.test(withoutTokens))
      ) {
        problems.push(`line ${String(lineOf(match.index))}: ${property}: ${value.trim()}`);
      }
    }
  } else {
    for (const match of text.matchAll(/(['"`])((?:\\.|(?!\1)[^\\])*)\1/g)) {
      const value = match[2];
      if (hex.test(value) || colourFunction.test(value)) {
        problems.push(`line ${String(lineOf(match.index))}: ${value.slice(0, 80)}`);
      }
    }
  }
  return problems;
}

function* sourceFiles(directory) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const full = path.join(directory, entry.name);
    if (entry.isDirectory()) yield* sourceFiles(full);
    else if (/\.(css|ts|tsx)$/.test(entry.name)) yield full;
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = path.resolve(import.meta.dirname, '..', 'apps', 'web', 'src');
  const allowed = new Set([path.join(root, 'styles', 'tokens.css')]);
  const failures = [];
  let checked = 0;
  for (const file of sourceFiles(root)) {
    // Tests may compare against measured values, and the API schema is generated.
    if (allowed.has(file) || /\.test\.tsx?$/.test(file) || file.endsWith('schema.ts')) continue;
    checked += 1;
    const kind = file.endsWith('.css') ? 'css' : 'ts';
    for (const problem of findRawColours(readFileSync(file, 'utf8'), kind)) {
      failures.push(`${path.relative(process.cwd(), file)} ${problem}`);
    }
  }
  if (failures.length > 0) {
    console.error(`Raw colours outside tokens.css:\n  ${failures.join('\n  ')}`);
    console.error('Use a token from apps/web/src/styles/tokens.css instead.');
    process.exit(1);
  }
  console.log(`No raw colours in ${String(checked)} web source files.`);
}
