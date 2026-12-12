# Engineering standards

**Status:** Principles Approved (P001 §1, §18). Specific rules Proposed; enforced by tools from Phase 01.

## General

- Solve the approved requirement with the least code that does it properly. Add an abstraction when a second real use appears.
- Names say what things mean. Comments explain why, not what.
- No commented-out code, unused code or unowned `TODO`. Link a `TODO` to a register entry.
- Business rules live in backend services, with tests. The frontend may repeat validation for convenience, never as the authority.
- Fail clearly. Do not hide errors or return a default that looks like real data.

## Rust

- `rustfmt` and `clippy` with warnings denied in CI.
- `unsafe` is forbidden in our crates.
- No `unwrap` or `expect` on paths that handle requests. Tests and startup checks may use them.
- Typed errors inside modules, mapped to API errors at the edge.
- Distinct types for identifiers and money, so they cannot be mixed up.
- Integer overflow in money is an error, never wrapped.
- Transactions are opened in services, stay short, and never include a network call.
- SQL lives in repository files. Queries are checked against the schema at build time where possible.

## TypeScript and React

- Strict mode. No `any`; use `unknown` and narrow it.
- API types are generated, not handwritten.
- Server data stays in the query library. Local state stays local. A global store needs a reason.
- Every data view handles loading, empty, error and permission-denied states.
- Money arrives as minor units and is formatted by one shared function. No arithmetic on money in components.
- Use semantic HTML first. ARIA only fills gaps.
- Text comes from the message catalogue; colours from tokens.

## SQL

- Lowercase snake_case, explicit column lists, no `SELECT *`.
- Tenant tables follow [MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md), enforced by test TEN-1.
- Constraints belong in the database as well as in code.

## Tests

- Test behaviour, not implementation. Every bug fix starts with a failing test.
- Use a real PostgreSQL database for integration tests. Row-level security and locking cannot be mocked usefully.
- Tests control time and randomness, run in any order and need no network.
- A test that fails at random is a defect. Quarantine needs an owner and a date.

## Logging

Structured logs with request ID, tenant ID and event name. Never personal data, tokens, codes or payloads from providers.

## Review checklist

Does it meet the requirement? Can another tenant reach it? What happens on retry, at the same time, and on failure? Is money exact? Does it work at 320px and by keyboard? Are tests and docs updated?
