import { defineConfig, devices } from '@playwright/test';

const inCi = Boolean(process.env.CI);

// scripts/e2e.mjs builds the app, applies migrations and sets API_PORT.
export default defineConfig({
  testDir: './tests',
  // Tests stop and start the one API process, so they cannot overlap.
  workers: 1,
  forbidOnly: inCi,
  retries: 0,
  reporter: inCi ? [['github'], ['html', { open: 'never' }]] : 'list',
  use: { baseURL: 'http://127.0.0.1:4173', trace: 'retain-on-failure' },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    ...(inCi
      ? [
          { name: 'firefox', use: { ...devices['Desktop Firefox'] } },
          { name: 'webkit', use: { ...devices['Desktop Safari'] } },
        ]
      : []),
  ],
  webServer: {
    command: 'npm run preview -w @tickevents/web',
    cwd: '../..',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: false,
    env: { API_PROXY_TARGET: `http://127.0.0.1:${process.env.API_PORT ?? ''}` },
  },
});
