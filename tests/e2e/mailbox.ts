import { spawn, type ChildProcess } from 'node:child_process';
import { once } from 'node:events';
import { readdir, readFile } from 'node:fs/promises';
import path from 'node:path';

function required(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`${name} is not set. Run the tests with: npm run test:e2e`);
  return value;
}

/** The real worker. It saves each message as a file instead of sending it. */
export class Mailbox {
  #worker: ChildProcess | undefined;

  start(): void {
    this.#worker = spawn(required('API_BINARY'), ['worker'], {
      env: { ...process.env, LOG_LEVEL: 'error' },
      stdio: ['ignore', 'inherit', 'inherit'],
    });
  }

  async stop(): Promise<void> {
    const worker = this.#worker;
    this.#worker = undefined;
    if (worker?.exitCode === null && worker.signalCode === null) {
      const exited = once(worker, 'exit');
      worker.kill();
      await exited;
    }
  }

  /** The link to a page of the app in the newest message to this person that has one. */
  async link(to: string, page: string): Promise<string> {
    const folder = required('EMAIL_FOLDER');
    const deadline = Date.now() + 20_000;
    while (Date.now() < deadline) {
      const files = (await readdir(folder).catch(() => [])).filter((file) => file.endsWith('.txt'));
      // Names begin with the time, so the last is the newest.
      for (const file of files.sort().reverse()) {
        const text = await readFile(path.join(folder, file), 'utf8');
        const link = new RegExp(`^http\\S+/${page}#\\S+$`, 'm').exec(text)?.[0];
        if (link && text.split(/\r?\n/, 1)[0] === `To: ${to}`) return link;
      }
      await new Promise((resolve) => setTimeout(resolve, 200));
    }
    throw new Error(`No message with a link to ${page} arrived`);
  }

  /** The newest message to this person with this subject, whole. */
  async message(to: string, subject: string): Promise<string> {
    const folder = required('EMAIL_FOLDER');
    const deadline = Date.now() + 20_000;
    while (Date.now() < deadline) {
      const files = (await readdir(folder).catch(() => [])).filter((file) => file.endsWith('.txt'));
      for (const file of files.sort().reverse()) {
        const text = await readFile(path.join(folder, file), 'utf8');
        const [first, second] = text.split(/\r?\n/, 2);
        if (first === `To: ${to}` && second === `Subject: ${subject}`) return text;
      }
      await new Promise((resolve) => setTimeout(resolve, 200));
    }
    throw new Error(`No message "${subject}" arrived`);
  }
}
