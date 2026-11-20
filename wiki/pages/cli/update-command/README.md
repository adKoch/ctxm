---
covers: [crates/cli/src/commands/update.rs, crates/cli/src/commands/update/**, crates/cli/src/commands/apply/reviewed.rs, crates/cli/src/commands/diff.rs, tests/e2e/tests/cli_update*.rs, tests/e2e/src/update_sandbox.rs]
reviewed: 2026-11-18
---
# `ctxm update` and `ctxm diff --incoming`

Built in TSK-035 (ADR-004, ADR-008, ADR-014). User-facing description: `docs/cli.md`. What the plan holds:
`../../core/history/plans/update/README.md`. The steps after planning are the apply's (`../apply-command/README.md`).
What it shares with `apply`: `sharing.md`.

## Flow (`commands/update.rs`, `update/planner.rs`)
1. The history is read **before** the library is opened (`applied_project`): no lock is "not managed by ctxm", a
   lock with no template is refused. No template argument (ADR-014; `update <template>` waits on the owner,
   REQ-009 §2a.4): every template moves together (TSK-156).
2. `Planner` pins every template of the history (name, source) to `library.commit()` (`previous`, `target`: lists
   in the lock's order) and calls `plan_update` with the first one as the request's and the `--var` values; the
   core moves them all (`../../core/history/plans/update/whole.md`). Every `UpdateError` is exit 1 with the core's
   message. `applied_named` (`update --all`) gives a project with several templates whole, too (TSK-166).
3. `--yes <id>` is compared before anything is printed, then **up to date** is checked (`UpdatePlan::is_up_to_date`,
   which the API's `getIncoming` uses too): the plan's history equals
   the sorted history before (same pin, values, files) and every file is `Unchanged` or `Skip`. It prints one line
   (porcelain `up-to-date`) and the files still conflicted ("Edit it" for one, porcelain `conflict` records), does
   not ask, and exits 0, or 2 if old conflicts are still marked.
4. Otherwise the apply's steps through a `Session` (planner, arguments, output, notices): review, notices (only
   `--all` has any), dry-run hint, question, re-plan after `y`, `write_all`, summary.
5. `Session::run` returns an `Outcome` (`update/outcome.rs`); `Outcome::exit_status` gives 3 when declined, 2 when
   written or up to date with `conflicted_files() > 0`, else 0. `Run` (library, arguments, output) makes one
   `Session` per project, so `--all` (`../update-all/README.md`) shares this flow.

A library commit that changes nothing in this template is not "up to date": the pin moves, so the review lists every
file `unchanged` and asks.

## `diff --incoming`
`update::incoming` makes the plan without `--var` and `question::print_diff` prints it, the same lines as `d`.
`<file>` must be a path of the plan (managed or a template target). It opens the library, so the library note (or
`library` record) is printed. Exit 0, conflicts or not.

## Tests
Unit: `update/review/tests.rs`, `porcelain/plan/tests.rs` (on `UpdatedFile` values), `outcome/tests.rs`. E2e:
`cli_update.rs` (merge,
up to date, conflict, porcelain), `cli_update_review.rs` (dry run, `--yes`, drop, keep, `d`, end of input, `--var`),
`cli_update_refusals.rs` (each refusal for both commands), `cli_diff.rs` (`--incoming`),
`cli_several_templates_update.rs` (two templates, `../unapply-command/taking-out.md`). The first four share
`ctxm_e2e::update_sandbox`: template `rust` (rendered `CLAUDE.md` with two sections, an executable `check.sh`,
`old.md`) applied through the binary at a first commit; `next_claude_md` commits a change, `WITHOUT_OLD` drops
`old.md`, `lock_without_templates` writes an empty lock.
