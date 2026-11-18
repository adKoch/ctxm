---
covers: [crates/core/src/history/own/**]
reviewed: 2026-11-18
---
# The own layer once applied

What `.ctxm/own.toml` and `.ctxm/own/` hold after a draft is applied, and how plans read them (TSK-167; REQ-009 §2a.8;
ADR-022 §4); the plan that writes them: `draft-apply.md`.

- `.ctxm/own.toml` (`OWN_LAYER_PATH`): `version = 1`, then `[[own]]` (`target`, `merge_type` only when set,
  `render`), in the draft's order; the TOML entry is shared with `draft.toml` (`history/own/entry.rs`). Each
  content, byte for byte, at `.ctxm/own/<target>` (`own_layer_content_path`).
- `read_own_layer(files, &history)` (empty without `own.toml`) checks targets as the draft does (write-plan rules,
  none inside `.ctxm/`), merge types, the version (`OwnLayerUnreadable`). A listed content that is missing, or a
  file the lock marks `.` that the layer does not list (also with no `own.toml`), is `MissingCopy { copy: "own" }`:
  the own part is in no stored copy, so planning on would lose it. `compose_own_layer(files, own)` writes it, removes contents it no longer lists
  (case ignored, read leniently with `listed_targets`) and `own.toml` itself when `own` is empty.
- **Managed (REQ-009 §2a.8):** a file the layer writes lists `.` (`OWN_LAYER`) last in its lock `templates`
  (`lock.md`, format 6); a file only it writes lists `["."]`. Its copies are kept like any file's, so status reports
  it `unchanged` until edited.
- Every plan reads the layer (`plan_update`, `plan_added`, `plan_taken_out`), so an update keeps the own parts on
  top; `start_draft` starts with it, so an own part changes through a draft.

