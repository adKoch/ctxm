---
covers: [crates/core/src/apply/**, crates/core/src/update/**, crates/core/src/unapply/**]
reviewed: 2026-11-09
---
# Plans

The pure plans over the project history (`../README.md`): each reads the lock and the stored copies, and returns what
a command shows in its review and then writes.

| Item | What it covers |
|---|---|
| `apply-plan.md` | Planning an apply: combined content, history, write plan, code-running marks, plan identifier |
| `attribution.md` | Line marks: which template, the own layer or the file before each planned line comes from |
| `apply-identifier.md` | How the apply plan identifier is built |
| `update-plan.md` | Planning an update: new render, 3-way merge per file, conflicts, dropped files, identifier |
| `update-whole.md` | Updating every template of a project as one whole: which templates each file belongs to |
| `dropped-files.md` | Files an update drops: `Drop` or `Keep`, what stays in the history |
| `unapply-plan.md` | Planning an unapply: request and refusals, history after, identifier |
| `unapply-restore.md` | The restore of one file: the 3-way merge, the table of situations, held originals |
| `original-flag.md` | The original executable flag: recorded at the first apply, kept by updates, restored by unapply |
