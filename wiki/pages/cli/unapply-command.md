---
covers: [crates/cli/src/commands/unapply.rs, crates/cli/src/commands/unapply/**, crates/cli/src/commands/apply/session.rs, tests/e2e/tests/cli_unapply*.rs, tests/e2e/src/unapply_sandbox.rs]
reviewed: 2026-10-13
---
# `ctxm unapply`

Built in TSK-036 (ADR-004, ADR-014, ADR-016; REQ-001 §6). User-facing description: `docs/cli.md`. What the plan
holds: `../core/history/plans/unapply-plan.md`. The steps after planning are the apply's (`apply-command.md`).

## Flow (`commands/unapply.rs`)
1. `Request::of`: no file is the template, `<file>` one file, `--take-original <file>` the original as it was;
   `--take-original` without a file is refused first (clap would accept it).
2. The history is read as `update` reads it (`update::planner::applied_project("an unapply")`): no lock is "not
   managed by ctxm", no template or several are refused. No library is opened.
3. `plan_unapply` with the request; every `UnapplyError` is exit 1 with the core's message (a conflicted file names
   `ctxm resolve`, a created file has no original).
4. `--yes` checked, review (`unapply/review.rs`, or `porcelain::unapply_plan`), dry-run hint, question, re-plan after
   `y`, write: the shared `apply/session.rs` (below).
5. The registry is read before the question only when the plan's history no longer lists the template
   (`template_left`; also for `<file>` and `--take-original` when they release the template's last file); after
   the write `Registration::remove` takes the project out. As for an apply, the summary is printed before a
   registry error (exit 1; `update-all/registry-file.md`).
6. Exit 0 after a write, kept files or not; 3 unless the answer is `y`.

## The shared session (`apply/session.rs`)
`ReviewedPlan` (`id`, `files`, `write_plan`; implemented for `ApplyPlan` there, `UpdatePlan` in `update.rs`,
`UnapplyPlan` in `unapply/review.rs`) and `Confirmation { command, inputs, yes }`: `check_same_plan` (the `--yes`
refusal names what can change: `LIBRARY_INPUTS` for apply and update, "the project's files" for unapply),
`agreed` (question, then the plan made again and compared) and `write`. `apply`, `update` and `unapply` all go
through it, so a change to these steps reaches the three commands; their messages are the same words with the
command's name.

## Review and summary (`unapply/review.rs`; after the write `unapply/review/summary.rs`)
- Heading per request: `unapply template <name> (commit, source)`, `unapply <file> (template <name>, ...)`, `take the
  original of <file>, discarding your edits to it (...)`.
- Change words `restore`, `remove`, `unchanged`, `keep` (`UnapplyChange::name` in the core, `kept` reasons
  `KeptReason::name`); marks only on `restore`
  (`unapply_marks`, as `code_running_changes` counts); the merge type is the history's. A restore that clears the
  executable bit (`UnappliedFile::clears_executable`, through `ReviewedFile::clears_executable`) shows
  `EXECUTABLE BIT REMOVED` and the porcelain mode `cleared` (TSK-045).
- A kept file's note is the core's `KeptReason` sentence and whether its original stays in `.ctxm/` (`Conflict`,
  `Deleted`: the file is held) or the file is no longer managed (`CreatedAndEdited`). `ReviewedFile::note` returns
  a `String` for this.
- `d` diff: `restore` from the file on disk to the original, `remove` to `/dev/null`.
- Summary: "nothing of ctxm is left" when the plan's history is `None`, "no longer uses it" when the template left
  but the history stays, else how many files went and how many the template still manages; held files are named
  with the finishing hint (`diff --original`, `--take-original`, or settle and `unapply <file>`).

## Tests
Unit: `unapply/review/tests.rs` (on `UnappliedFile` values), `porcelain/plan/tests.rs`, `porcelain/tests.rs`. E2e:
`cli_unapply.rs` (full unapply, one file, the last file, `--take-original`, porcelain), `cli_unapply_review.rs`
(dry run, marks, kept file finished with `--take-original`, `--yes`, `d`, end of input), `cli_unapply_refusals.rs`
(each refusal, a registry that cannot be saved), `cli_unapply_folders.rs` (the user's folders stay, the
cleared bit in the review; own builders). They share `ctxm_e2e::unapply_sandbox::applied_team`: the user's
`CLAUDE.md` and executable `run.sh`, then template `team` (a Markdown section, `run.sh` replaced, `notes.md` created)
applied through the binary; the conflicted case uses `update_sandbox`.
