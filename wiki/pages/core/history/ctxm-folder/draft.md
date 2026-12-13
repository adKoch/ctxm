---
covers: [crates/core/src/draft/**, crates/core/src/history/layout.rs]
reviewed: 2026-12-13
---
# The draft

A project's one draft is stored in `.ctxm/draft/` and read, written and removed by core (TSK-157,
`crates/core/src/draft/`; REQ-009 §2.3, §2a.2–2a.3, §2a.7; ADR-022 §4).

## What it holds
- `Draft { instances, values, commit, own }`: `DraftInstance { name, presets, pin, values }` entries in the order they
  were added (never sorted: it is the planning order, REQ-009 §2.1, REQ-014 §3), project-wide values, the library
  commit it was made at, and the own layer.
- `OwnFragment { target, merge_type: Option<MergeType>, render, content }`: one per target, set like a template
  entry (`None` takes the format's default). There is no executable flag.
- Edits (`model.rs`, `pinned.rs`): `pin_for_draft` / `pin_instance_for_draft` choose a pin and check the template and
  presets at it; `Draft::add_template` / `add_instance` refuse a listed `(template, presets)` pair (`AlreadyListed`);
  `remove_template` / `remove_instance`, `set_var`, and `remove_var` resolve bare names (`../instances.md`), refusing
  ambiguous preset instances (`Ambiguous`) or unlisted targets (`NotListed`).

## Where it lives
- `.ctxm/draft/draft.toml` (`DRAFT_PATH`): writes the oldest format that represents the draft — `1` (plain `templates`
  without pins), `2` (plain `templates` with `[pins.<template>]`), or `3` (`[[instances]]` with `presets`, optional
  `version`/`commit` pin, and instance-scoped `values`; `templates` and `pins` refused in format 3 as `KeyReplaced`).
  All three versions `1..=3` are read. Contents of `[[own]]` are not in `draft.toml`.
- Each own fragment's content, byte for byte, at `.ctxm/draft/own/<target>` (`own_fragment_path`), so a BOM, CRLF or
  non-UTF-8 bytes survive and a git diff of the project shows it as a file.
- Paths come from `history/layout.rs`, exported by `history` with `is_in_history_folder`.

## Calls
- `read_draft(files)`: `None` when there is no `draft.toml` (nothing is written); else the checked draft with every
  content read. A listed content missing is `DraftError::MissingContent(target)`.
- `compose_draft(files, &draft)` returns the `WritePlan` storing `draft.toml`, each content, and removals of dropped
  contents (case ignored); writes stay inside `.ctxm/` and are all or nothing (`../project-files/README.md`).
- `start_draft` and `preview_draft` (TSK-160): `draft-preview.md`; `plan_draft` (TSK-167): `draft-apply.md`.
- `compose_draft_removal(files)` removes `draft.toml` and its listed contents; the lock and stored copies stay, and
  empty folders inside `.ctxm/` go (`../project-files/write-refusals.md`). With no draft it is a no-op.
- Both compose calls read the stored target list leniently (canonical targets, case ignored), so an unreadable draft can
  still be replaced or dropped. Limits: hand-made files under `own/` not in the list stay; a non-TOML list (conflict
  markers) reads as empty; a case-only rename keeps the old file on case-sensitive file systems.

## Checks (`Draft::validate`, on store and on read)
- Template names `check_relative`, each once (`DuplicateTemplate`); commit printable ASCII, not empty (as the lock's).
- Value names by the template variable rule (`InvalidValue`, `../../rendering/README.md`).
- Own targets: the rules apply holds template targets to, by building a `WritePlan` of them (`UnsafeTarget` with its
  `PathProblem`, `DuplicateTarget` with case ignored, `TargetIsFolder`), then none inside `.ctxm/` in any letter case
  (`TargetInsideHistoryFolder`). An unknown merge type is `UnknownMergeType { target, merge_type }`.
- Each listed instance's presets (`InvalidPreset`), scoped values (`InvalidValue`), and pin (`InvalidPin`) are checked;
  duplicate `(template, presets)` pairs are `DuplicateTemplate`; a v2 pin of an unlisted template is
  `PinWithoutTemplate`; `[pins]` in format 1 and `[[instances]]` in formats 1–2 are `NeedsVersion`.
- Versions other than `1..=3` are `UnsupportedVersion` (read first, leniently), unknown keys `Unreadable`; every
  message names the part, escaped (ADR-008).

## Tests
`crates/core/src/draft/tests/` on `MemoryProject`: round trips (`round_trip.rs`), refusals on store and read
(`refusals.rs`), removal (`removal.rs`); starting and previewing: `draft-preview.md`.
