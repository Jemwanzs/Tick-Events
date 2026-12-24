import { defineConfig, devices } from '@playwright/test';

import base from './playwright.config.ts';

// Screenshots for a phase's completion report, taken on demand and never in CI:
// npm run test:e2e -- --config=playwright.evidence.config.ts
export default defineConfig({
  ...base,
  testDir: './evidence',
  timeout: 300_000,
  reporter: 'list',
  // UTC, so that no picture shows where the computer that took it is.
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'], timezoneId: 'UTC' } }],
});
