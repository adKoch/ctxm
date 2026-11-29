---
covers: [crates/core/src/draft/**, crates/core/src/history/layout.rs]
reviewed: 2026-11-28
---
# The draft

A project's one draft is stored in `.ctxm/draft/` and read, written and removed by core (TSK-157,
`crates/core/src/draft/`; REQ-009 §2.3, §2a.2–2a.3, §2a.7; ADR-022 §4).

## What it holds
- `Draft { templates, pins, values, commit, own }`: template names in the order they were added (never sorted: it is the
  flattening order, REQ-009 §2.1), each template's pin when it has one (`plans/apply/pins.md`), the project values, the
  library commit it was made at, and the own layer.
- `OwnFragment { target, merge_type: Option<MergeType>, render, content }`: one per target, set like a template
  entry (`None` takes the format's default). There is no executable flag.
- Edits (`model.rs`, `pinned.rs`): `pin_for_draft` chooses a pin (`choose_pin`) and refuses a template that does not
  read there; `Draft::add_template` refuses a listed one (`AlreadyListed`); `lists_template` asks; `remove_template`
  takes one out with its pin and refuses one the draft does not list (`NotListed`).

## Where it lives
- `.ctxm/draft/draft.toml` (`DRAFT_PATH`): `version` (2 when it holds a pin, else 1), `commit`, `templates`,
  `[pins.<template>]`, `[values]`, `[[own]]` (`target`,
  `merge_type` only when set, `render`). Contents are not in it.
- Each own fragment's content, byte for byte, at `.ctxm/draft/own/<target>` (`own_fragment_path`), so a BOM, CRLF or
  non-UTF-8 bytes survive and a git diff of the project shows it as a file.
- Paths come from `history/layout.rs`, exported by `history` with `is_in_history_folder`.

## Calls
- `read_draft(files)`: `None` when there is no `draft.toml` (nothing is written); else the checked draft with every
  content read. A listed content missing is `DraftError::MissingContent(target)`.
- `compose_draft(files, &draft)` returns the `WritePlan` storing it: `draft.toml`, each content, and removals of the
  contents the stored draft lists and this one does not (case ignored). The caller runs `write_all`, as with
  `compose_save` (`../project-files/README.md`), so writes are all or nothing and stay inside `.ctxm/`.
- `start_draft` and `preview_draft` (TSK-160): `draft-preview.md`; `plan_draft`, applying it (TSK-167):
  `draft-apply.md`.
- `compose_draft_removal(files)` removes `draft.toml` and every content it lists; the lock and stored copies stay.
  The adapter removes the folders that empties inside `.ctxm/`, `.ctxm/` itself when nothing else is in it
  (`../project-files/write-refusals.md`). With no draft the plan removes only an absent file: no error.
- Both compose calls read the stored target list leniently (no checks, only canonical targets, each once with case
  ignored), so a draft that no longer reads can still be replaced or dropped. Limit: a content file the list does not
  name (a hand-made file under `own/`) is not removed, as the port cannot list a folder. A stored list that is not
  TOML at all (git conflict markers) reads as empty, so its files stay; a case-only rename keeps the old file on a
  case-sensitive file system. Both need an owner decision, not a quick fix.

## Checks (`Draft::validate`, on store and on read)
- Template names `check_relative`, each once (`DuplicateTemplate`); commit printable ASCII, not empty (as the lock's).
- Value names by the template variable rule (`InvalidValue`, `../../rendering/README.md`).
- Own targets: the rules apply holds template targets to, by building a `WritePlan` of them (`UnsafeTarget` with its
  `PathProblem`, `DuplicateTarget` with case ignored, `TargetIsFolder`), then none inside `.ctxm/` in any letter case
  (`TargetInsideHistoryFolder`). An unknown merge type is `UnknownMergeType { target, merge_type }`.
- Each listed template's pin is checked as a lock's is (`InvalidPin`); a table of an unlisted one is
  `PinWithoutTemplate` on
  read, and `[pins]` in format 1 `NeedsVersion` (`../plans/apply/pins.md`).
- Versions other than 1 and 2 are `UnsupportedVersion` (read first, leniently), unknown keys `Unreadable`; every message
  names the
  part, escaped (ADR-008).

## Tests
`crates/core/src/draft/tests/` on `MemoryProject`: round trips (`round_trip.rs`), refusals on store and read
(`refusals.rs`), removal (`removal.rs`); starting and previewing: `draft-preview.md`.
