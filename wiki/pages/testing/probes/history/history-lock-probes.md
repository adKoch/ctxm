---
covers: [crates/core/src/history/**, crates/core/src/apply/**]
reviewed: 2026-11-29
---
# Probing the history lock, a write port and the apply plan

Hostile cases to run against the history lock, the project write port and the apply plan.

- A probe crate calling `parse_lock` with about 30 hand-written locks covers the hostile-lock matrix in one run
  (under a minute in release). Shapes: `.CTXM/...`, `.ctxm` bare, `a/.ctxm/x` (accepted: only the top folder is
  history), `CLAUDE.md` + `claude.md` (accepted: duplicates compare case-sensitively), `a` + `a/b` (accepted by the
  lock, refused later by `WritePlan`), `.ctxm::$INDEX_ALLOCATION/x` (accepted: `:` is allowed; on NTFS it names the
  `.ctxm` folder), a quoted key `"\u001b[2J"` (a serde message may echo it raw).
- Byte-exact round trip: `render(parse(render(h))) == render(h)` for values with newlines, quotes and backslashes.
- **Time every check over all files** at two sizes (20k and 100k files). "For each path, scan all paths"
  (`starts_with(key + "/")`) took 30 s at 100k against 1 s; a sorted set with `range(key + "/"..)` is O(n log n).
  Also probe the sibling that sorts between `k` and `k/` (`k-x`, since `-` < `/`). Now: lock 20k/100k/200k files in
  0.19/1.0/2.1 s, `WritePlan::new` in 0.01/0.09/0.21 s (release).
- `to_lowercase()` is not what a file system folds: `aσ`/`aς` (NTFS upper-cases both to Σ) and NFC against NFD `é`
  (one file on APFS) pass the core. The adapter, which sees the real file system, must catch the rest.
- **Hostile pins** (REQ-010): in a lock's `commit`, a branch, a tag (a release's own too), `HEAD~1`, 3 or 41 digits, the
  id of a tag object or a blob, and digits that fit several commits; beside a `version`, an abbreviation; a version
  whose tag moved or is gone. Each is refused by every reader, naming the template, and nothing is written
  (`cli_lock_pin_refusals.rs`, `cli_pin_object_ids.rs`; the ids: `object_ids.rs`, `../../e2e/fixtures-with-releases.md`;
  the rules: `../../../core/history/version-pins/README.md`).
- Questions for any write port: a managed path through an in-project symlink (`.ctxm/` or `.ctxm/rendered` itself a
  link) is no escape but still redirects writes; a managed file that is itself a link (`CLAUDE.md -> AGENTS.md`):
  refused, followed or replaced?; what the error says when the rollback itself fails; whether a missing stored copy
  can be told from an absent one. Answers: `../../../core/history/project-files/README.md`.

## Probing an apply plan

From the TSK-014 review; the plan is in `../../../core/history/plans/apply/README.md`. The core plans through
`plan_applying_to`; the core tests pin to a commit with `plan_first_at_any_commit` (`library/tests/apply_at_commit.rs`),
so a probe of pins plans as callers do.

- **Quick probe:** `git archive <ref> crates Cargo.toml Cargo.lock tests` into a copy, add a `probe.rs` under
  `crates/core/src/apply/tests/` (register `mod probe;`) and run it as `../../../development/git-work/worktrees.md` says
  (`scripts/test.sh --crate ctxm-core probe_ -- --nocapture`). `MemoryStore` and `MemoryProject` are reachable from
  any core
  test module
  (`../../tiers.md`, Shared unit-test doubles).
- **Target absent and present:** run each template twice. A merge type the handler lacks (`toml-merge` on `.json` or
  `.md`, `append` on `.toml`) must be refused both times. This found a bug: the first fragment of a new target once
  skipped `combine`, so only the "present" run refused (ADR-011).
- **Worth a line each:** an existing file with `skip-if-exists` then `markdown-merge` (the lock records the second
  type); every fragment skipped (only the lock is written, and the template then counts as applied).
