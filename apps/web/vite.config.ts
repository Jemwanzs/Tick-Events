import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// The browser sees one origin, so no cross-origin access is needed.
const target = process.env.API_PROXY_TARGET ?? 'http://127.0.0.1:8080';
const proxy = { '/api': { target } };

// The browser tests run under the same policy as production. Keep it equal to the
// one in Caddyfile.
const headers = {
  'content-security-policy':
    "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; manifest-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
};

export default defineConfig(({ command }) => ({
  plugins: [react()],
  define: {
    // Connection details are for developers. A normal build leaves their code out,
    // so a public site cannot show them by mistake. The API also refuses them in
    // production. The browser tests turn them on.
    __DIAGNOSTICS__: command === 'serve' || process.env.WEB_DIAGNOSTICS === 'true',
  },
  // Keeps images as files, so the content security policy can refuse data: addresses.
  build: { assetsInlineLimit: 0 },
  server: { host: '127.0.0.1', port: 5173, strictPort: true, proxy },
  preview: { host: '127.0.0.1', port: 4173, strictPort: true, proxy, headers },
  test: { environment: 'jsdom', include: ['src/**/*.test.{ts,tsx}'] },
}));
