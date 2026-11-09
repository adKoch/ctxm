---
covers: [crates/library-git/src/write/**, crates/library-git/src/tests/describe.rs]
reviewed: 2026-11-05
---
# Probing a description save

The refusals of `store_description` and the states that prove each leaves `HEAD`, `status` and the file unchanged.

Tests: `crates/library-git/src/tests/describe.rs`. Each refusal leaves `HEAD`, `status` and the file unchanged.
- `Stale`: a commit since `read_at`.
- `Unsaved`, the change kept: `template.toml` edited, staged (disk reverted too), or replaced by a symlink.
- `UnknownTemplate`: a missing or non-canonical name, a committed symlink as `template.toml` or its folder (TSK-076).
- No commit for the same description; a bare repository gets the commit only.
- Probed with a scratch probe crate (`../git-adapter-probes.md`; TSK-070): a held `.git/index.lock`, another handle
  staging, detached
  `HEAD`, an executable `template.toml`, `core.autocrlf=true`.
