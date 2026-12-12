// Fails if a relative link in the documentation, or its heading anchor, is broken.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const list = ['ls-files', '-z', '--cached', '--others', '--exclude-standard', '*.md'];
const files = execFileSync('git', list, { cwd: root, encoding: 'utf8' })
  .split('\0')
  .filter((file) => file && existsSync(path.join(root, file)));

const withoutCode = (file) =>
  readFileSync(path.join(root, file), 'utf8').replace(/^```[\s\S]*?^```/gm, '');
const toAnchor = (heading) =>
  heading
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, '')
    .replace(/\s/g, '-');
const anchors = (file) =>
  new Set([...withoutCode(file).matchAll(/^#{1,6} (.+)$/gm)].map((match) => toAnchor(match[1])));

const problems = [];
let links = 0;
for (const file of files) {
  for (const [, link] of withoutCode(file).matchAll(/\]\(([^)\s]+)\)/g)) {
    if (/^[a-z]+:/i.test(link)) continue;
    links += 1;
    const [target, anchor] = link.split('#');
    const resolved = target ? path.join(path.dirname(file), target) : file;
    if (!existsSync(path.join(root, resolved))) problems.push(`${file}: missing ${link}`);
    else if (anchor && !anchors(resolved).has(anchor)) problems.push(`${file}: no heading ${link}`);
  }
}
if (problems.length > 0) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log(`${links} links in ${files.length} documents resolve.`);
