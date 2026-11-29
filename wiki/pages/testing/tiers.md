---
covers: [scripts/check.sh, scripts/audit.sh, scripts/check-default-shell.sh, scripts/test.sh, CLAUDE.md, .claude/rules/nix.md, crates/core/src/history/tests/memory_files.rs, crates/core/src/library/tests/memory_store.rs]
reviewed: 2026-11-27
---
# Verification tiers

Source: the Verification section of `CLAUDE.md` and rule 7 of `.claude/rules/nix.md` (the time budget); they are the
authority.

| Tier | Contents | Who, when |
|---|---|---|
| minimal | build, lint, format, unit tests, golden vectors, wiki check, API contract check, notices check, hidden-characters check, default-shell check | worker each change; reviewer once |
| full | minimal plus end-to-end tests of CLI, server and web UI | tester at each milestone and the release end |

- The minimal tier is `scripts/check.sh`. `tests/e2e` is a workspace member, so its Rust tests (`tests/e2e/tests/`,
  through the built binary) run in `scripts/test.sh` and so in the minimal tier; what only the full tier adds is the
  scripted journeys (`tests/e2e/release/`), the browser check (`../web-ui/checks/browser-check.md`) and the testers' own
  runs. Once `web/package.json` exists it includes the web checks (TSK-019): type check (`svelte-check`), Biome lint and
  format check, Vitest, and `web/scripts/check-dist.mjs` on the built page (`../development/scripts/README.md`,
  `../development/web/README.md`).
- A task merges after review PASS and is tested at the next milestone.
- A worker runs only the minimal tier; one e2e test to understand a failure is fine.
- The dependency audit, `scripts/audit.sh`, is in no tier and not a step of `scripts/check.sh`: the minimal tier
  never needs the advisory data (owner, 2026-11-20, D1). The reviewer runs it once per review beside the minimal
  tier, the tester at each milestone and the final test; it takes seconds once its shell is
  entered (`../security/audit/README.md`).
- A check run stays under 5 minutes: `scripts/check.sh` stops at its time budget, 300 s by default
  (`../development/script-budgets/README.md`). Keep it so with shared fixtures, temporary projects, no repeated runs.
- Final testing starts with a scope review of existing tests.

Rules for tiers are owner rules in `CLAUDE.md` (Verification); they are not repeated as rule lines here.

## Shared unit-test doubles
The core's port doubles serve every core test module: `crate::history::tests::memory_files::MemoryProject` and
`crate::library::tests::memory_store::MemoryStore`; a test that needs releases or a library with a past takes
`MemoryLibrary` (`../core/library/versions/port/double.md`). Their test modules are `pub(crate)` under `#[cfg(test)]`,
so test support stays out of product code. Import them by that path; never load a file again with `#[path]`, which
compiles a second copy and needs `dead_code` and `clippy::duplicate_mod` allowances (TSK-033). E2e fixtures:
`e2e/README.md`.

See `e2e/README.md`, `../development/scripts/README.md`.
