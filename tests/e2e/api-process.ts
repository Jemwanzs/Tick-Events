import { spawn, type ChildProcess } from 'node:child_process';
import { once } from 'node:events';

function required(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`${name} is not set. Run the tests with: npm run test:e2e`);
  return value;
}

/** The real API, started and stopped by the tests. */
export class ApiProcess {
  #child: ChildProcess | undefined;

  async start(): Promise<void> {
    const port = required('API_PORT');
    const child = spawn(required('API_BINARY'), ['api'], {
      env: { ...process.env, APP_ENV: 'development', PORT: port, LOG_LEVEL: 'warn' },
      stdio: ['ignore', 'inherit', 'inherit'],
    });
    this.#child = child;
    const deadline = Date.now() + 20_000;
    while (Date.now() < deadline) {
      if (child.exitCode !== null) throw new Error('The API stopped during startup');
      const ready = await fetch(`http://127.0.0.1:${port}/health/ready`).catch(() => undefined);
      if (ready?.ok) return;
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    throw new Error('The API did not become ready');
  }

  async stop(): Promise<void> {
    const child = this.#child;
    this.#child = undefined;
    if (child?.exitCode !== null || child.signalCode !== null) return;
    const exited = once(child, 'exit');
    child.kill();
    await exited;
  }
}
