// Runs Cargo for the backend. Keeps the commands the same on every system.
//   node scripts/backend.mjs run -- api
//   node scripts/backend.mjs test
//   node scripts/backend.mjs openapi     writes backend/openapi.json
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import path from 'node:path';

const backend = path.resolve(import.meta.dirname, '..', 'backend');
const [command, ...rest] = process.argv.slice(2);
// Uses the committed query checks, so building needs no database.
const env = { SQLX_OFFLINE: 'true', ...process.env };

const commands = {
  run: () =>
    execFileSync('cargo', ['run', '--locked', '--bin', 'tickevents', ...rest], {
      cwd: backend,
      env,
      stdio: 'inherit',
    }),
  test: () =>
    execFileSync('cargo', ['test', '--locked', '--workspace', ...rest], {
      cwd: backend,
      env,
      stdio: 'inherit',
    }),
  openapi: () => {
    const args = ['run', '--locked', '--quiet', '--bin', 'tickevents', '--', 'openapi'];
    const document = execFileSync('cargo', args, {
      cwd: backend,
      env,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'inherit'],
    });
    writeFileSync(path.join(backend, 'openapi.json'), document);
  },
};

if (!Object.hasOwn(commands, command)) {
  console.error('Usage: node scripts/backend.mjs <run|test|openapi> [arguments]');
  process.exit(1);
}
try {
  commands[command]();
} catch (error) {
  // Cargo has already explained the failure.
  process.exit(error.status ?? 1);
}
