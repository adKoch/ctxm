---
covers: [crates/core/src/update/**]
reviewed: 2026-10-31
---
# Files an update drops

Detail of `plan_update` (`README.md`) for a managed file that is no longer in the template, or whose every
fragment is now skipped.

- Unedited (disk equals `rendered`) means `Drop`: removed when the apply created it, restored to its base when it
  existed before (deleting a user's own file would lose it); it leaves the history and both stored copies go
  (`Release` in `../../project-files/README.md`).
- Edited or deleted means `Keep`: left as it is, listed by `UpdatePlan::kept_files`, and still counted when it was
  conflicted.
- A `Keep` file that existed before the first apply stays in the history unchanged, copies included: its base is the
  only copy of the user's original (REQ-001 P1, ADR-004), which unapply restores. One the apply created is released.

Probing it: `../../../../testing/probes/history/update-probes.md`.
