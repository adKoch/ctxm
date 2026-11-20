---
covers: [crates/core/src/apply/**]
reviewed: 2026-11-20
---
# What a planned file says

The fields of one `PlannedFile` in an apply plan (`README.md`): its change, merge type, executable flag and code-running marks.

`PlannedFile { path, change, merge_type, before, content, executable, risks, warnings }`.
- `change`: `Create`, `Modify` (bytes or executable flag differ), `Unchanged`, or `Skip`.
- **Skip:** a handler warns only when it left the content as it was, so a fragment without a warning took effect. A
  target where no fragment took effect (all `skip-if-exists`, no merge type on an unknown type, unreadable input)
  is left alone and **not managed**: not in the history, not written. When no target is managed, the lock still
  names the template (a second apply is `AlreadyApplied`); `ctxm apply` says so (`../../../../cli/apply-command/README.md`).
- `merge_type` (also the lock's) is that of the first fragment that took effect: the template's, else the format
  default (`markdown-merge`, `toml-merge`), else `replace` for a file the fragment created.
- `executable`: the existing file's flag or any effective fragment's (a user's script keeps its bit).
- `risks`: why the file can run code (`CodeRisk`, listed in `../../../../security/README.md`), from the public
  `apply::risks_of(path, content, executable)`, which a resolution with content uses too (`../../resolve.md`).
  `ApplyPlan::code_running_changes` counts created or modified files with a risk. So `risks` is set on every planned
  file, `Unchanged` ones too, and the count only on those written: compare both, not the count alone.

