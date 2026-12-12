# Session handover

Newest session first. Replace details that are out of date; keep a short history.

## Session 002: 2026-12-12, Phase 01

**Goal:** build the approved full-stack foundation.

**Done**

- Pushed Phase 00 to `main` and recorded approval (D-015).
- Built the API, database logins and migration, web skeleton, tests, CI workflow and container file on `feat/p01-foundation`.
- Results for each criterion are in [PROJECT_STATUS](PROJECT_STATUS.md#phase-01-acceptance).

**Not done, and why**

- The branch is not pushed, because that needs approval. CI has therefore never run.
- The container and `compose.yaml` are untested, because Docker does not start on this computer.

**Uncertain:** the first CI run may expose differences on Linux, in Firefox or in WebKit. The container's stop behaviour is checked only there.

**What the next session must know**

1. This computer still has Node.js 22.16.0 (GAP-019). The previous session used a temporary copy of version 24.
2. The project database runs on port 5433, separate from the PostgreSQL server already on 5432. Stop it with `npm run db:stop`.
3. Disk space is nearly exhausted (GAP-020). `backend/target` can be deleted safely and rebuilds.
4. TypeScript stays on 5.9 until the linter and type generator support 7.
5. The first-load JavaScript is already about 108 KB compressed, against a proposed 150 KB budget. Watch this in Phase 02.
6. PostgreSQL 17 is a Phase 01 choice. Review it before the first staging database (D-107).

**Next step:** after approval, push, open the pull request, make CI pass, then submit the final Phase 01 report. Do not start Phase 02 before approval.

## Session 001: 2026-12-12, Phase 00

**Goal:** initialize the project and write the documentation baseline from Development Prompt 001.

**Found**

- The local folder was empty and not a Git repository.
- The GitHub repository is private, reachable and has no commits.

**Done**

- Initialized Git on `main` and linked `origin`.
- Wrote root guidance files and the documentation in `docs/`.
- Stored two brand boards as reference material.
- Checked links and identifiers, calculated colour contrast, and checked the financial arithmetic.
- Did initial desk research on Kenyan rules, Railway limits and library versions.

**Not done, on purpose**

- No application code, deployment, push or GitHub settings change.
- No accepted ADRs, because the recommendations are not approved yet.

**Waiting for the owner**

See "Decisions needed now" in [PROJECT_STATUS](PROJECT_STATUS.md#decisions-needed-now).

**What the next session must know**

1. Do not start Phase 01 without recorded approval. Once given, update the decision log first, then write the queued [ADRs](../adr/README.md).
2. Local tool problems: see session 002.
3. Library versions in [TECHNOLOGY_STACK](../04-architecture/TECHNOLOGY_STACK.md) were read on 2026-12-12 and will be out of date.
4. Two traps to remember: the database's default login can bypass row-level security, and iPhone browsers need a bundled QR decoder.
5. The payment design depends on D-201. Do not choose a provider in code before it is settled.
6. The earlier concept document was seen only in part (GAP-004). Ask for the full version before specifying P05 onwards.

**Branch and commit:** `main`; see `git log`. Not pushed.

## Template

```text
## Session NNN: date, phase
Goal:
Done:
Not done, and why:
Tests run and results:
Broken or uncertain:
Decisions needed:
Next step:
Branch and commit:
```
