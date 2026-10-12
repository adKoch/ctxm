---
covers: [crates/core/src/history/**, crates/core/src/apply/plan.rs, crates/core/src/update/**, crates/core/src/unapply/**]
reviewed: 2026-10-12
---
# The original's executable flag

Built in TSK-040 (ADR-016 decision 2, ADR-004): a file that existed before the first apply comes back from an unapply
with the executable flag it had then.

## Where it is kept
- `ManagedFile.base_executable: Option<bool>`, lock key `base_executable` (format version 3,
  `../ctxm-folder.md`). Written only with `base = true`; with `base = false` it is `Inconsistent` on save and read.
- **Apply** (`apply::plan::managed_file`): the flag of the file before the apply, for every target that existed.
- **Update:** a managed file keeps the first apply's value (`..managed.clone()` in `update/kept.rs`), as it keeps the
  base copy; a new target records it as an apply does. An update's `Drop` restore keeps the file's own flag
  (`original_flag: false`): only an unapply gives the original's back.
- **Older locks** (versions 1, 2) read with `None`: unknown.

## The unapply (`unapply/file.rs`)
- A `Restore` gets the recorded flag; unknown keeps the file's own (as before TSK-040). Merged bytes equal to the file
  on disk but a different flag still make a `Restore`. Files not restored keep their own flag.
- The review: `UnappliedFile.executable_before` → `executable`, and `original_flag` (`OriginalFlag::Recorded(bool)`,
  `Unknown`, `NoOriginal`; `Display` for the report).

## How the port carries it
- `Release::Restore { bytes, executable, original_flag }`: `original_flag: true` with `executable: false` becomes
  `FileChange::restore_plain`, whose `clears_executable()` is true. It is the only change that clears an existing
  bit; `FileChange::write` never does (`../write-refusals.md`).
- The field is private to `FileChange`, so `FileAction` and the file-system adapter are unchanged. `MemoryProject`
  models the adapter (a write keeps an existing bit unless the change clears it). The file-system adapter reads
  `clears_executable()` and clears every x, keeping the other bits (TSK-044,
  `../../../architecture/project-fs-adapter.md`).
- Identifiers: a write's mode byte is 0 plain, 1 executable, 2 clears the bit; only an unapply writes 2, so apply and
  update identifiers are as before.

Tests: `unapply/tests/flag.rs`, `history/tests/lock_versions.rs`, `history/tests/update_save.rs`.
