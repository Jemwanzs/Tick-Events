# Technology stack

**Status:** Core stack Approved and fixed (P001 §4). Supporting libraries are Proposed unless stated.

## Core, approved

| Layer | Technology |
|---|---|
| Frontend | React, Vite, TypeScript, PWA capabilities where appropriate |
| Backend | Rust, versioned API |
| Database | PostgreSQL |
| Source control | Git, GitHub |
| Hosting | Railway |

## Versions observed on 2026-12-12

Read from crates.io, the npm registry and nodejs.org. They are a snapshot for planning, not pinned choices. Exact versions in use are in the lockfiles.

| Item | Version | Licence |
|---|---|---|
| React | 19.3.1 | MIT |
| Vite | 8.4.2 | MIT |
| TypeScript | 7.0.2 | Apache-2.0 |
| Node.js LTS lines | 24.24.0, 26.15.0 | |
| Rust, installed locally | 1.96.1 | |

**TypeScript is pinned to 5.9.3.** On 2026-12-12, typescript-eslint required a version below 6.1 and openapi-typescript required 5.x. Move to 7 when both support it.

## Supporting libraries for Phase 01

Approved with the [Phase 01 plan](../07-development/PHASE_01_PLAN.md) (D-015) and in use.

| Need | Recommended | Seen version, licence | Reason | Alternative |
|---|---|---|---|---|
| HTTP framework | Axum with Tokio (D-101) | 0.8.9, MIT | Maintained with Tokio; uses the shared Tower middleware | Actix Web |
| Database access and migrations | SQLx (D-102) | 0.9.1, MIT or Apache-2.0 | Plain SQL checked at compile time; suits row-level security and careful locking | Diesel, SeaORM |
| HTTP middleware | tower-http | 0.7.1, MIT | Body limit, cross-origin rules, panic handling | Hand-written |
| API description | utoipa, OpenAPI (D-115) | 6.0.0, MIT or Apache-2.0 | Contract is generated from Rust types | Hand-written OpenAPI |
| TypeScript API types | openapi-typescript | 7.13.0, MIT | Types only; no runtime code | orval |
| Logging | tracing | 0.1.44, MIT | Standard for Tokio services | |
| Errors | thiserror | 2.0.21, MIT or Apache-2.0 | Typed errors | |
| Routing | React Router | 8.5.4, MIT | Mature; code splitting. Needs Node 22.22 or later | TanStack Router |
| Server state | TanStack Query | 5.108.7, MIT | Caching, retries, request states | Hand-written |
| Unit tests | Vitest, `cargo test` | 5.1.2, MIT | Shares Vite configuration | Jest |
| Browser tests | Playwright | 1.66.0, Apache-2.0 | Chromium, WebKit and Firefox | Cypress |
| Database for browser tests | node-postgres (`pg`), with its types (`@types/pg`) | 8.23.1, MIT | Makes the tests' own database. Development tool only, not shipped | `psql`, which not every computer has |
| Accessibility tests | axe-core for Playwright | 4.14.1, MPL-2.0 | Development tool only, not shipped | |

Axum, tower-http, utoipa and SQLx compile and pass tests together at these versions.

Small supporting libraries added in Phase 01: secrecy (hides secrets in logs), time, uuid, serde, proptest (generated tests), Testing Library, jsdom, ESLint and Prettier. SQLx uses the operating system's certificates, because its bundled list has a licence outside the [dependency policy](../07-development/DEPENDENCY_POLICY.md).

Added under P002: `@fontsource-variable/outfit` 5.3.1 (OFL-1.1), the Outfit font files, served from our own site. Styling is plain CSS with variables, so it does not decide D-110.

Approved for Phase 02 (D-021, [ADR 0004](../adr/0004-frontend-libraries.md)): Tailwind CSS 4 over our tokens, React Aria Components, React Intl, and React Hook Form with Valibot. Each is installed in the milestone that first uses it. Installed in P02-M1: Tailwind CSS 4.3.5 with `@tailwindcss/vite` (build only), React Aria Components 1.23.0. Installed in P02-M3: Lucide icons, `lucide-react` 1.91.0 (ISC), as a small runtime library under the [dependency policy](../07-development/DEPENDENCY_POLICY.md) (D-122). Each icon is its own module, and lint allows imports only through `shared/ui/icons.ts`. Installed in P02-M4: React Hook Form 7.93.0 and Valibot 1.6.0 (D-021; 13.4 KB compressed together, on form screens only), `@internationalized/date` 3.12.4 (Apache-2.0, part of React Aria; 4.2 KB) for timezone arithmetic, and `libphonenumber-js` 1.13.18 (MIT; 28.4 KB, on screens with a phone field) under the dependency policy (D-124). The Valibot adapter is 30 lines of our own, in place of another package. Installed in P02-M8: React Intl 12.2.3 (BSD-3-Clause; 11.8 KB compressed on every page), and its ICU message parser `@formatjs/icu-messageformat-parser` 3.5.23 (MIT), which React Intl already ships; it is declared directly because the pseudo-language and the catalogue tests use it. Installed in P03-M7: `uqr` 0.1.3 (MIT, no dependencies of its own), which turns the address for an authenticator app into the squares of a QR code, on the page for two-step sign-in only. Its counterpart in tests is `qr` 0.7.2 (MIT or Apache-2.0, development only), which reads the code back.

**Proposed, not in use:** Caddy 2.11 (Apache-2.0) as the production web server (D-118). It is configuration and a container base image, not application code. The alternative is serving the files from the Rust API.

## Evaluate in later phases

| Need | Candidate | Phase | Points to settle |
|---|---|---|---|
| Infrastructure definition | `railway` package (MIT) with `.railway/railway.ts` | Staging | Replaces Railway's older `railway.json` |
| Password hashing | `argon2` 0.6 (RustCrypto, MIT or Apache-2.0) (D-133) | P03 | In use since P03-M4, with `getrandom` and `unicode-normalization`, which were already present. Tune the cost on the host before launch |
| Encryption and one-time codes | `ring` 0.17 (Apache-2.0 and ISC) (D-157) | P03 | In use since P03-M6. Already present for TLS, so nothing was added to the build. The codes are tested against the published examples of RFC 6238 |
| Passkeys | `webauthn-rs` 0.6 (kanidm, MPL-2.0) (D-289, D-041) | P04 | In use since P04-X2, pure Rust, without OpenSSL. MPL-2.0 is allowed for its five crates only, in `deny.toml` |
| Sessions | Server-side opaque sessions (D-111) | P03 | Built in P03-M4 as a small module. A library would not fit our row-level policies |
| Background jobs | PostgreSQL queue (D-112) | P03 | Built in P03-M3 as a small module. A library would bring its own tables, outside our isolation rules |
| Calling providers over HTTPS | `hyper` 1.13 with `hyper-rustls` 0.27 (D-131) | P03 | In use since P03-M3 |
| Object storage | S3-compatible bucket | P05 | Provider, region, cost |
| Pass rendering | QR crate, SVG to PNG or PDF | P08 | Fonts, scripts, print size |
| QR scanning | Native `BarcodeDetector` with a ZXing WebAssembly fallback | P10 | iOS Safari has no default `BarcodeDetector`, so the fallback is required |
| PWA | vite-plugin-pwa or a hand-written service worker | P10 | Update behaviour during an event |
| Live updates | Server-Sent Events (D-113) | P10 | Proxy timeouts |
| Cache and rate limits across replicas | PostgreSQL first, Redis if measured need. Limits use it since P03-M2, with `hmac` and `sha2` (RustCrypto, MIT or Apache-2.0), which SQLx already brought in | P03 onwards | Added cost and operations |

## Package and runtime choices

- **Node.js 24 LTS** (D-106). The local machine has 22.16.0, which is older than React Router 8 and some other tools require.
- **npm workspaces** (D-106). npm is installed and sufficient. pnpm is faster but adds another tool.
- **PostgreSQL:** use the newest major version that Railway supports and that has had at least one minor release. Use the same major version everywhere.

## Sources

- [React on npm](https://www.npmjs.com/package/react), [crates.io](https://crates.io), [Node.js releases](https://nodejs.org/en/about/previous-releases)
- [BarcodeDetector browser support](https://caniuse.com/mdn-api_barcodedetector)
- [Vibration browser support](https://caniuse.com/mdn-api_navigator_vibrate)
