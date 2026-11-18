# Reviewing apply of an added template (TSK-154)
- `plan_applying` returns `Applying::Added(UpdatePlan)` for a project with templates: check the CLI's added review
  shows drop notes and CONFLICT (it reuses `apply::review::file_lines` over `ReviewedFile`, so `drop`/`keep` notes
  come from `update/review.rs`'s impl).
- User doc `docs/cli.md` describes apply refusals; a task that changes them without `docs/cli.md` in scope leaves it
  stale: file a proposed item.
