---
covers: [scripts/check.sh, scripts/test.sh, .claude/rules/verification.md, crates/core/src/history/tests/memory_files.rs, crates/core/src/library/tests/memory_store.rs]
reviewed: 2026-10-11
---
# Verification tiers

Source: `.claude/rules/verification.md` (read it; it is the authority).

| Tier | Contents | Who, when |
|---|---|---|
| minimal | build, lint, format, unit tests, golden vectors, wiki check | worker each change; reviewer once |
| full | minimal plus end-to-end tests of CLI, server and web UI | tester at each milestone and the release end |

- The minimal tier is `scripts/check.sh`.
- A task merges after review PASS and is tested at the next milestone.
- A worker runs only the minimal tier; one e2e test to understand a failure is fine.
- A check run should stay under 5 minutes: shared fixtures, temporary projects, no repeated runs.
- Final testing starts with a scope review of existing tests.

Rules for tiers are owner rules in `.claude/rules/verification.md`; they are not repeated as rule lines here.

## Shared unit-test doubles
The core's port doubles serve every core test module: `crate::history::tests::memory_files::MemoryProject` and
`crate::library::tests::memory_store::MemoryStore`. Their test modules are `pub(crate)` under `#[cfg(test)]`, so
test support stays out of product code. Import them by that path; never load a file again with `#[path]`, which
compiles a second copy and needs `dead_code` and `clippy::duplicate_mod` allowances (TSK-033). E2e fixtures:
`e2e.md`.

See `e2e.md`, `../development/scripts.md`.
