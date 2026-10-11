# Apply plan probes (merge type on new targets)

Found in TSK-014 review (2026-10-11).

- A quick probe of the apply plan: copy the commit with `git archive <ref> crates Cargo.toml Cargo.lock tests`, add a
  `probe.rs` under `crates/core/src/apply/tests/` (register `mod probe;`), and run from the worktree root
  `nix develop --command bash -c "cd <copy> && CARGO_TARGET_DIR=<worktree>/target cargo test -q -p ctxm-core probe_ -- --nocapture"`.
  The test doubles `MemoryStore` / `MemoryProject` are reachable there through the apply tests' `#[path]` modules.
- Shape that found a bug: run each template twice, once with the target absent and once present. A merge type the
  handler lacks (`toml-merge` on `.json`/`.md`, `append` on `.toml`) must be refused in both; the first fragment of a
  new target never reaches `combine`, so only the "present" run refused it (template-toml.md says the apply must run
  `combine` for every entry, ADR-011).
- Also worth a line each: existing file with `skip-if-exists` then `markdown-merge` (the lock should record the
  second); every fragment skipped (only the lock is written, and the template then counts as applied).
