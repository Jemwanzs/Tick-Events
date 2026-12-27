import { defineConfig, devices } from '@playwright/test';

const inCi = Boolean(process.env.CI);

// Two servers run at once on purpose, so Vite's guard against that is bypassed.
const preview = (port: number, directory: string) => ({
  command: `npm run preview -w @tickevents/web -- --port ${String(port)} --outDir ${directory} --bypass-lock`,
  cwd: '../..',
  url: `http://127.0.0.1:${String(port)}`,
  reuseExistingServer: false,
  env: { API_PROXY_TARGET: `http://127.0.0.1:${process.env.API_PORT ?? ''}` },
});

// scripts/e2e.mjs builds the app, applies migrations and sets API_PORT.
export default defineConfig({
  testDir: './tests',
  // Tests stop and start the one API process, so they cannot overlap.
  workers: 1,
  forbidOnly: inCi,
  retries: 0,
  // A layout test audits three pages, which is slow on a busy computer.
  timeout: 60_000,
  reporter: inCi ? [['github'], ['html', { open: 'never' }]] : 'list',
  use: {
    // localhost, not an address: passkeys belong to a domain name (D-197).
    baseURL: 'http://localhost:4173',
    trace: 'retain-on-failure',
    // A control that never comes fails its own step, not the whole test much later.
    actionTimeout: 15_000,
  },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    ...(inCi
      ? [
          { name: 'firefox', use: { ...devices['Desktop Firefox'] } },
          { name: 'webkit', use: { ...devices['Desktop Safari'] } },
        ]
      : []),
  ],
  webServer: [
    preview(4173, '../../.local/web-diagnostics'),
    // The build that visitors get.
    preview(4174, 'dist'),
  ],
});
