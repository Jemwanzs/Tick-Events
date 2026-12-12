// Builds everything, applies migrations and runs the browser tests.
import { execFileSync } from 'node:child_process';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const windows = process.platform === 'win32';
const run = (program, args, options = {}) =>
  execFileSync(program, args, { cwd: root, stdio: 'inherit', ...options });
// npm is a script on Windows, so run it through Node rather than a shell.
const npm = (...args) => run(process.execPath, [process.env.npm_execpath, ...args], { env });

const binary = path.join(
  root,
  'backend',
  'target',
  'debug',
  windows ? 'tickevents.exe' : 'tickevents',
);
const env = { SQLX_OFFLINE: 'true', ...process.env, API_PORT: '8089', API_BINARY: binary };

try {
  run('cargo', ['build', '--locked', '--bin', 'tickevents'], {
    cwd: path.join(root, 'backend'),
    env,
  });
  run(binary, ['migrate'], { env });
  npm('run', 'build');
  npm('run', 'test', '-w', '@tickevents/e2e', '--', ...process.argv.slice(2));
} catch (error) {
  process.exit(error.status ?? 1);
}
