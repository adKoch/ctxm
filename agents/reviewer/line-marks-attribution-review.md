# Reviewing line marks (TSK-159, 2026-11-18)

- Marks live in `Target::marks` (`apply/targets.rs`) and `ApplyPlan::marks(path)`, worked out around `combine` by a
  diffy alignment in `apply/attribution.rs`; handlers are untouched. Invariant to check in any later change: one mark
  per `split_inclusive('\n')` line of the content, also after a warned (skipped) fragment.
- A whole-file reset is detected only from the entry's explicit `merge_type == Some(Replace)`; a default merge type
  never resets marks.
- `apply/plan.rs` sat at 201 lines before TSK-159 (unmarked over the 200-line limit of clean-code §11); anything added
  there pushes it further.
