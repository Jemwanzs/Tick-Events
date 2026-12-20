import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// The browser sees one origin, so no cross-origin access is needed.
const target = process.env.API_PROXY_TARGET ?? 'http://127.0.0.1:8080';
const proxy = { '/api': { target } };

// The browser tests run under the same policy as production. Keep it equal to the
// one in Caddyfile.
// The style hashes allow exactly two fixed stylesheets that React Aria adds, and no
// other inline style (D-121): touch-action for instant taps (usePress), and
// overscroll-behavior while a dialog is open (usePreventScroll). If a library update
// changes either text, the browser tests fail with the new hash.
const headers = {
  'content-security-policy':
    "default-src 'none'; script-src 'self'; style-src 'self' 'sha256-38RhXrc7EdReTKsOm23ZPOCUgniTUUcjky8QOOrQx6o=' 'sha256-gYiS/BvZvRcK27JIXTuwhZ3hs2+VJ1X+2gUlE+farlg='; img-src 'self'; font-src 'self'; connect-src 'self'; manifest-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
};

export default defineConfig(({ command }) => ({
  plugins: [react(), tailwindcss()],
  define: {
    // Connection details are for developers. A normal build leaves their code out,
    // so a public site cannot show them by mistake. The API also refuses them in
    // production. The browser tests turn them on.
    __DIAGNOSTICS__: command === 'serve' || process.env.WEB_DIAGNOSTICS === 'true',
    // The account pages need the API, which is not hosted yet (P03-A6). Until it is, a
    // normal build leaves them out, so that nobody finds a form that cannot work.
    __ACCOUNTS__: command === 'serve' || process.env.WEB_ACCOUNTS === 'true',
  },
  // Keeps images as files, so the content security policy can refuse data: addresses.
  build: { assetsInlineLimit: 0 },
  server: { host: '127.0.0.1', port: 5173, strictPort: true, proxy },
  preview: { host: '127.0.0.1', port: 4173, strictPort: true, proxy, headers },
  test: { environment: 'jsdom', include: ['src/**/*.test.{ts,tsx}'] },
}));
