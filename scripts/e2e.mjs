// Builds everything, prepares a database of its own and runs the browser tests.
import { execFileSync } from 'node:child_process';
import { rmSync } from 'node:fs';
import path from 'node:path';

import pg from 'pg';

const root = path.resolve(import.meta.dirname, '..');
const windows = process.platform === 'win32';
const run = (program, args, options = {}) =>
  execFileSync(program, args, { cwd: root, stdio: 'inherit', ...options });
// npm is a script on Windows, so run it through Node rather than a shell.
const npm = (...args) =>
  run(process.execPath, [process.env.npm_execpath, ...args], {
    env: args.includes('build:diagnostics')
      ? { ...env, WEB_DIAGNOSTICS: 'true', WEB_ACCOUNTS: 'true' }
      : env,
  });

const binary = path.join(
  root,
  'backend',
  'target',
  'debug',
  windows ? 'tickevents.exe' : 'tickevents',
);
// The tests never use the development database: their worker would take its messages.
const database = 'tickevents_browser_tests';
const mail = path.join(root, '.local', 'browser-tests-mail');
const setting = (name) => {
  const value = process.env[name];
  if (!value) throw new Error(`${name} is not set. See .env.example.`);
  return value;
};
const inTestDatabase = (name) => {
  const url = new URL(setting(name));
  url.pathname = `/${database}`;
  return url.href;
};
const env = {
  SQLX_OFFLINE: 'true',
  ...process.env,
  API_PORT: '8089',
  API_BINARY: binary,
  DATABASE_URL: inTestDatabase('DATABASE_URL'),
  MIGRATION_DATABASE_URL: inTestDatabase('MIGRATION_DATABASE_URL'),
  // The page under test, so that its requests are accepted and links lead to it.
  WEB_ORIGIN: 'http://127.0.0.1:4173',
  // Whatever .env says, tests send no email.
  EMAIL_TRANSPORT: 'folder',
  EMAIL_FOLDER: mail,
};

async function freshDatabase() {
  const admin = new pg.Client({ connectionString: setting('TEST_ADMIN_DATABASE_URL') });
  await admin.connect();
  try {
    await admin.query(`DROP DATABASE IF EXISTS ${database} WITH (FORCE)`);
    await admin.query(`CREATE DATABASE ${database} OWNER tickevents_migrator`);
  } finally {
    await admin.end();
  }
}

try {
  run('cargo', ['build', '--locked', '--bin', 'tickevents'], {
    cwd: path.join(root, 'backend'),
    env,
  });
  await freshDatabase();
  rmSync(mail, { recursive: true, force: true });
  run(binary, ['migrate'], { env });
  // The tests use a build with connection details and the account pages, and also
  // check that a normal build has neither.
  npm('run', 'build');
  npm('run', 'build:diagnostics', '-w', '@tickevents/web');
  npm('run', 'test', '-w', '@tickevents/e2e', '--', ...process.argv.slice(2));
} catch (error) {
  // A program that failed has explained itself already.
  if (error.status === undefined) console.error(error);
  process.exit(error.status ?? 1);
}
