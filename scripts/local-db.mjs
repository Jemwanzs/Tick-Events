// Runs a private PostgreSQL for this project from programs already installed,
// for computers without Docker. Data lives in .local/ and other servers on the
// computer are not touched. Docker users can run `docker compose up -d --wait`.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const data = path.join(root, '.local', 'postgres');
const log = path.join(root, '.local', 'postgres.log');
const PORT = '5433';
const password = 'local-only';
const exe = process.platform === 'win32' ? '.exe' : '';

function findPrograms() {
  const places = [process.env.PG_BIN, ...(process.env.PATH ?? '').split(path.delimiter)];
  if (process.platform === 'win32') {
    const base = path.join(process.env.ProgramFiles ?? 'C:\\Program Files', 'PostgreSQL');
    if (existsSync(base)) {
      const versions = readdirSync(base).sort((a, b) => Number(b) - Number(a));
      places.push(...versions.map((version) => path.join(base, version, 'bin')));
    }
  }
  const found = places.find((dir) => dir && existsSync(path.join(dir, `initdb${exe}`)));
  if (!found) {
    throw new Error('PostgreSQL programs not found. Install PostgreSQL 17 or set PG_BIN.');
  }
  return found;
}

const bin = findPrograms();
// Output is not captured, because on Windows the server would hold the pipe open.
const run = (program, args, env = {}) =>
  execFileSync(path.join(bin, program + exe), args, {
    stdio: ['ignore', 'ignore', 'inherit'],
    env: { ...process.env, ...env },
  });

function isRunning() {
  try {
    run('pg_ctl', ['status', '-D', data]);
    return true;
  } catch {
    return false;
  }
}

function launch() {
  // The server keeps whatever output streams it is given. Sharing ours would hang
  // any command that reads from this script, such as a pipe. Errors go to the log.
  const options = `-p ${PORT} -h 127.0.0.1`;
  try {
    execFileSync(
      path.join(bin, `pg_ctl${exe}`),
      ['start', '-w', '-D', data, '-l', log, '-o', options],
      { stdio: 'ignore' },
    );
  } catch {
    throw new Error(`PostgreSQL did not start. See ${log}`);
  }
}

function start() {
  if (existsSync(path.join(data, 'PG_VERSION'))) {
    if (!isRunning()) launch();
    return;
  }
  mkdirSync(path.dirname(data), { recursive: true });
  const passwordFile = path.join(root, '.local', 'admin-password');
  writeFileSync(passwordFile, password, { mode: 0o600 });
  try {
    run('initdb', [
      ...['-D', data, '-U', 'postgres', '-A', 'scram-sha-256', '-E', 'UTF8'],
      ...['--locale=C', `--pwfile=${passwordFile}`],
    ]);
  } finally {
    rmSync(passwordFile, { force: true });
  }
  launch();
  run(
    'psql',
    [
      ...['-X', '-h', '127.0.0.1', '-p', PORT, '-U', 'postgres', '-d', 'postgres'],
      ...['-f', path.join(root, 'backend', 'database', 'bootstrap.sql')],
    ],
    {
      PGPASSWORD: password,
      TICKEVENTS_MIGRATOR_PASSWORD: password,
      TICKEVENTS_APP_PASSWORD: password,
    },
  );
}

function stop() {
  if (isRunning()) run('pg_ctl', ['stop', '-w', '-m', 'fast', '-D', data]);
}

const commands = {
  start,
  stop,
  reset() {
    stop();
    rmSync(data, { recursive: true, force: true });
    start();
  },
};
const command = process.argv[2];
if (!Object.hasOwn(commands, command)) {
  console.error('Usage: node scripts/local-db.mjs <start|stop|reset>');
  process.exit(1);
}
commands[command]();
console.log(`Local database: ${command} done (port ${PORT}).`);
