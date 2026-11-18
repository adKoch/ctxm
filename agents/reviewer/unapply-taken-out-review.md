# Reviewing "take one template out" (TSK-155)

- Shape: `unapply::plan_unapplying` -> `Unapplying::{Last, Others(UpdatePlan)}`. Others = `update::plan_taken_out`
  (plan_whole without the template) + `GiveBack` hook for files only the removed template wrote (0.6 restore table).
- Things worth probing: a held file keeps the taken-out template listed in the lock, so a later `plan_update` /
  `plan_whole` renders it again (its section comes back into shared files); `pin_after` may pick a held-only
  template's pin.
- `update/plan.rs` now imports `crate::unapply` (finish_taken_out, taken_out_id): update <-> unapply depend on each
  other inside core; no wiki rule forbids it.
- The B-only file's `KeptReason` is lost when mapped to `UpdateChange::Keep`; the CLI's update review text for Keep is
  generic ("edited or deleted here").
- Quick function-length scan: an awk over `fn` .. closing `}` at the same indent finds >20-line functions fast.
- Concurrent tasks: `git merge-tree --write-tree <other-branch> <commit>` prints only a tree id when clean.
