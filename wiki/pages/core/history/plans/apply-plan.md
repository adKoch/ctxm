---
covers: [crates/core/src/apply/**]
reviewed: 2026-10-12
---
# Planning an apply

Built in TSK-014 (ADR-008, ADR-014 §3). `plan_apply(library, project, &ApplyRequest)`
works out everything an apply does and writes nothing: the project port is only read (`&dyn ProjectFiles`). The
caller shows the plan, then runs `ProjectFiles::write_all(plan.write_plan())`.

## Input
`ApplyRequest { template, source, commit, values, project }`. `source` and `commit` are the pin the caller opened the
library at (the port has no commit); they go into the history as given. `values` are the project values.

## Steps, in order
1. **Refusals first.** A lock listing this template gives `ApplyError::AlreadyApplied` (its text points to
   `ctxm update`); any other applied template gives `OtherTemplateApplied` (one template per project in 0.1, Leader
   decision 2026-10-11). A value name a fragment could not reach is `History(InvalidValue)`.
2. **Flatten** (`../../library/flattening.md`). A directory fragment becomes one fragment per file below it, the target
   being the entry's target plus the file's path inside the directory, checked with `check_relative`. Each file's
   executable flag comes from `LibraryStore::is_executable`.
3. **Render** all fragments with `RenderContext::new(defaults, values, built-ins)`; any failure is
   `ApplyError::Render` with every failing fragment and no content (`../rendering/README.md`); a variable with no
   default and no value is the strict "undefined value" error.
4. **Combine per target**, targets in order of first appearance, fragments in template order. A target that does
   not exist gets its first fragment's bytes as they are, after `combine` onto an empty file checked its merge type
  .
   The handler comes from the extension, case ignored: `.md`/`.markdown` Markdown, `.toml` TOML, else plain text
   when both sides are UTF-8, whole-file otherwise. `HandlerError` (a merge type the handler lacks) refuses the plan.
5. **History and write plan** via `compose_save` (`../project-files.md`): its refusals (a target inside `.ctxm/`, two
   targets that are one file ignoring case) are `ApplyError::History`; a target the port cannot read (symlink,
   folder) is `ApplyError::Project`. An existing target's flag is recorded (`original-flag.md`).

## What a planned file says
`PlannedFile { path, change, merge_type, before, content, executable, risks, warnings }`.
- `change`: `Create`, `Modify` (bytes or executable flag differ), `Unchanged`, or `Skip`.
- **Skip:** a handler warns only when it left the content as it was, so a fragment without a warning took effect. A
  target where no fragment took effect (all `skip-if-exists`, no merge type on an unknown type, unreadable input)
  is left alone and **not managed**: not in the history, not written. When no target is managed, the lock still
  names the template (a second apply is `AlreadyApplied`); `ctxm apply` says so (`../../../cli/apply-command.md`).
- `merge_type` (also the lock's) is that of the first fragment that took effect: the template's, else the format
  default (`markdown-merge`, `toml-merge`), else `replace` for a file the fragment created.
- `executable`: the existing file's flag or any effective fragment's (a user's script keeps its bit).
- `risks`: why the file can run code (`CodeRisk`, listed in `../../../security/README.md`), from the public
  `apply::risks_of(path, content, executable)`, which a resolution with content uses too (`../resolve.md`).
  `ApplyPlan::code_running_changes` counts created or modified files with a risk.

## The identifier
`ApplyPlan::id` is hex SHA-256 (`sha2`) over a version tag, the request, every fragment, every target's
bytes before, and the write plan, each field length prefixed. The same inputs give the same id on any build; any
change gives another. Cryptographic, so the `--yes` rule (`../update-and-unapply.md`)
holds against a library that changes between the dry run and the run.

## Tests and update
Tests: `crates/core/src/apply/tests/` (a module per topic), over the shared in-memory doubles
`crate::history::tests::memory_files::MemoryProject` and
`crate::library::tests::memory_store::MemoryStore`. The update (TSK-015, `update-plan.md`) reuses the
fragments, targets, identity and code-mark modules; an apply's rendered copy equals what went on disk, so it is the
update's merge base.
