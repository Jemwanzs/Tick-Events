# Changelog

Notable changes to Tick'Events, newest first. The format follows Keep a Changelog. Versioning rules are in [RELEASE_MANAGEMENT.md](docs/09-infrastructure/RELEASE_MANAGEMENT.md).

## Unreleased

### Added

- Phase 00 documentation baseline: product, business, brand, architecture, modules, security, development, quality, infrastructure and governance.
- Standing development guide (`CLAUDE.md`) and repository hygiene files.
- Two supplied brand boards, stored as reference material.

- Phase 01 foundation: Rust API with health and status endpoints, PostgreSQL roles and migrations, React skeleton, exact money type, automated tests, CI workflow and container file.
- Foundation screen with the approved "TE" logo, Outfit, light, dark and system themes, and live connection checks for developers.
- Public status endpoint, and configurable request and database limits.
- Web server and container files for later hosting.

### Fixed

- `npm run db:start` no longer hangs when its output is piped on Windows.

No product features exist yet.
