---
covers: [crates/core/src/apply/**]
reviewed: 2026-10-12
---
# Planning an apply

Built in TSK-014 (`crates/core/src/apply/`; ADR-008, ADR-014 §3). `plan_apply(library, project, &ApplyRequest)`
works out everything an apply does and writes nothing: the project port is only read (`&dyn ProjectFiles`). The
caller shows the plan, then runs `ProjectFiles::write_all(plan.write_plan())`.

## Input
`ApplyRequest { template, source, commit, values, project }`. `source` and `commit` are the pin the caller opened the
library at (the port has no commit); they go into the history as given. `values` are the project values; a lock
without templates (values only) contributes its values under them.

## Steps, in order
1. **Refusals first.** A lock listing this template gives `ApplyError::AlreadyApplied` (its text points to
   `ctxm update`); any other applied template gives `OtherTemplateApplied` (one template per project in 0.1, Leader
   decision 2026-10-11). A value name a fragment could not reach is `History(InvalidValue)`.
2. **Flatten** (`../library/flattening.md`). A directory fragment becomes one fragment per file below it, the target
   being the entry's target plus the file's path inside the directory, checked with `check_relative`. Each file's
   executable flag comes from `LibraryStore::is_executable`.
3. **Render** all fragments with `RenderContext::new(defaults, values, built-ins)`; any failure is
   `ApplyError::Render` with every failing fragment and no content (`../rendering/README.md`). A variable with no
   default and no value is MiniJinja's strict "undefined value" error, naming fragment and line.
4. **Combine per target**, targets in order of first appearance, fragments in template order. A target that does
   not exist gets its first fragment's bytes as they are; later fragments are combined onto the result. The handler
   comes from the extension, letter case ignored: `.md`/`.markdown` Markdown, `.toml` TOML, anything else plain text
   when both sides are UTF-8, whole-file otherwise. `HandlerError` (a merge type the handler lacks) refuses the plan.
5. **History and write plan** via `compose_save` (`project-files.md`): its refusals (a target inside `.ctxm/`, two
   targets that are one file ignoring case) are `ApplyError::History`; a target the port cannot read (symlink,
   folder) is `ApplyError::Project`.

## What a planned file says
`PlannedFile { path, change, merge_type, before, content, executable, risks, warnings }`.
- `change`: `Create`, `Modify` (bytes or executable flag differ), `Unchanged`, or `Skip`.
- **Skip:** a handler warns only when it left the content as it was, so a fragment without a warning took effect. A
  target where no fragment took effect (all `skip-if-exists`, no merge type on an unknown type, unreadable input)
  is left alone and **not managed**: not in the history, not written.
- `merge_type` (also the lock's) is that of the first fragment that took effect: the template's, else the format
  default (`markdown-merge`, `toml-merge`), else `replace` for a file the fragment created.
- `executable` is the existing file's flag or any effective fragment's, so an apply never clears the bit of a
  user's script.
- `risks`: why the file can run code (`CodeRisk`, listed in `../../security/README.md`).
  `ApplyPlan::code_running_changes` counts created or modified files with a risk.

## The identifier
`ApplyPlan::id` is hex SHA-256 (`sha2`) over a version tag, the request, the values, every fragment (entry, flags,
stored and rendered bytes), every target's bytes before, and the write plan, each field length prefixed. The same
inputs give the same id on any build; any changed byte, value or merge type gives another. Cryptographic, so the
`--yes` rule (`update-and-unapply.md`) holds against a library that changes between the dry run and the run.

## For update (TSK-015)
The rendered copy of an apply equals what goes on disk (no local edits yet). The lock keeps one merge type per file;
an update re-reads the per-fragment merge types from the template.

Tests: `crates/core/src/apply/tests/` with `MemoryProject` and `MemoryStore` loaded from their test folders.
