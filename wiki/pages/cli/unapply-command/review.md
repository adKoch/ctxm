---
covers: [crates/cli/src/commands/unapply/review.rs, crates/cli/src/commands/unapply/review/**]
reviewed: 2026-11-18
---
# The unapply's review and summary

What `ctxm unapply` prints for a 0.6 request (`unapply/review.rs`; after the write `unapply/review/summary.rs`); one
template of several is `taking-out.md`.

## Review
- Heading per request: `unapply template <name> (commit, source)` (`Everything`, or `--template` on the only
  template), `unapply <file> (template <name>, ...)`, `take the original of <file>, discarding your edits to it
  (...)`.
- Change words `restore`, `remove`, `unchanged`, `keep` (`UnapplyChange::name` in the core, `kept` reasons
  `KeptReason::name`); marks only on `restore`
  (`unapply_marks`, as `code_running_changes` counts); the merge type is the history's. A restore that clears the
  executable bit (`UnappliedFile::clears_executable`, through `ReviewedFile::clears_executable`) shows
  `EXECUTABLE BIT REMOVED` and the porcelain mode `cleared` (TSK-045).
- A kept file's note is the core's `KeptReason` sentence and whether its original stays in `.ctxm/` (`Conflict`,
  `Deleted`: the file is held) or the file is no longer managed (`CreatedAndEdited`). `ReviewedFile::note` returns
  a `String` for this.
- `d` diff: `restore` from the file on disk to the original, `remove` to `/dev/null`.

## Summary
"nothing of ctxm is left" when the plan's history is `None`, "no longer uses it" when the template left but the
history stays, else how many files went and how many the template still manages; held files are named with the
finishing hint (`diff --original`, `--take-original`, or settle and `unapply <file>`). `held_line` and
`FINISH_HINT` are shared with `taking-out.md`'s summary.
