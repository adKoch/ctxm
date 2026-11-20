---
covers: [crates/core/src/apply/**, crates/core/src/update/**, crates/core/src/unapply/**, crates/core/src/draft/**]
reviewed: 2026-11-18
---
# Plans

The pure plans over the project history (`../README.md`): each reads the lock and the stored copies, and returns what
a command shows in its review and then writes.

| Item | What it covers |
|---|---|
| `apply/` | Planning an apply (`README.md`); what a planned file says (`planned-file.md`); line marks (`attribution.md`); the plan identifier (`identifier.md`) |
| `update/` | Planning an update (`README.md`); updating every template as one whole (`whole.md`); adding a template, the own layer, a draft (`adding-and-own-layer.md`); files an update drops (`dropped-files.md`) |
| `unapply-plan/` | Planning an unapply: request and refusals, history after, identifier (`README.md`); the restore of one file (`restore.md`) and with several templates (`restore-several.md`); one template of several, every template (`several.md`) |
| `original-flag.md` | The original executable flag: recorded at the first apply, kept by updates, restored by unapply |

## Module dependencies
No rule keeps the core's plan modules apart, and they lean on each other: `unapply` uses `update::merge`,
`update::files` and `plan_taken_out`; `update/whole/recording.rs` uses `unapply::finish_taken_out` and
`taken_out_id`; `apply` plans an added template through `update`. A change in one reaches the others. The shared
review and write steps in the CLI are in `../../../cli/apply-command/README.md`.
