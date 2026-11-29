---
covers: [crates/cli/src/commands/update.rs, crates/cli/src/commands/update/**, crates/cli/src/commands/apply/reviewed.rs]
reviewed: 2026-11-29
---
# What `update` shares with `apply`

The review, question and write that `ctxm update` takes from `apply`, and the records it adds to the porcelain.

- `apply/reviewed.rs`: trait `ReviewedFile` (path, change word, merge type shown, marks, warnings, note, conflicted,
  `diffed` → `Sides { before, after }`), implemented for `PlannedFile` there and `UpdatedFile` in `update/review.rs`.
  `apply/review.rs` (`file_lines`, `code_running_count`, `dry_run_hint`) and `apply/question.rs` (`confirmed`,
  `print_diff`) are generic over it, so a change to the review reaches both commands (and `unapply`). `--yes`, the
  question with its re-plan and the write are `apply/session.rs` over the shared `commands/confirmation.rs`
  (`../unapply-command/README.md`).
- The diff of a removed file goes to `/dev/null` (`Current::Missing`), a created one from `/dev/null`.
- Porcelain: `update_plan` reuses the `plan`, `change`, `mark` and `warning` records through a private `FileFacts`
  (`porcelain/plan.rs`, `../output-and-exit-codes/porcelain.md`);
  new are the words `drop`/`keep`, the `conflict` record and `up-to-date`. `update_marks` follows
  `UpdatePlan::code_running_changes` (create, modify, drop). Several templates: `plan` names the first; `applied`
  and `up-to-date` come once per template.
- `review::Pins` holds lists; `templates_named` gives `template a` / `templates a, b`; the heading shows the first
  template's commit pair, and `review/pin_lines.rs` names the pin each other template moves from and to (`coding.1-b`,
  `nix (commit <c>)`), with `!! DOWNGRADE` on a move to an older version, unless the heading tells every move.
  `update/review/conflicts.rs`: the conflict lines of every `UpdatePlan` review (update, `apply/added.rs`,
  `unapply/taking_out/review.rs`).

