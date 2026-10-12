---
covers: [crates/core/src/apply/**]
reviewed: 2026-10-11
---
# Apply plan probes

Probes for `plan_apply` (`../../core/history/plans/apply-plan.md`), from the TSK-014 review.

- **Quick probe:** `git archive <ref> crates Cargo.toml Cargo.lock tests` into a copy, add a `probe.rs` under
  `crates/core/src/apply/tests/` (register `mod probe;`) and run it as `working-in-worktrees.md` says
  (`cargo test -q -p ctxm-core probe_ -- --nocapture`). `MemoryStore` and `MemoryProject` are reachable from any core
  test module
  (`../tiers.md`, Shared unit-test doubles).
- **Target absent and present:** run each template twice. A merge type the handler lacks (`toml-merge` on `.json` or
  `.md`, `append` on `.toml`) must be refused both times. This found a bug: the first fragment of a new target once
  skipped `combine`, so only the "present" run refused (ADR-011).
- **Worth a line each:** an existing file with `skip-if-exists` then `markdown-merge` (the lock records the second
  type); every fragment skipped (only the lock is written, and the template then counts as applied).
