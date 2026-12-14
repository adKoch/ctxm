---
covers: [crates/cli/src/commands/apply.rs, crates/cli/src/commands/named.rs, crates/cli/src/commands/apply/planner.rs, crates/cli/src/commands/apply/**, crates/cli/src/environment.rs, tests/e2e/tests/cli_apply*.rs]
reviewed: 2026-12-14
---
# `ctxm apply`

Built in TSK-031 (ADR-008, ADR-014 §3). User-facing description: `docs/cli.md`. The review step's rules:
`../../core/history/update-and-unapply.md`; what the plan holds: `../../core/history/plans/apply/README.md`.

## Flow (`commands/apply.rs`)
1. Read `<template>[(p1,p2)][@<version>] [-p <preset>]... [--commit]` (`commands/named.rs`, shared with `show`,
   `draft add` and `update`, built on `InstanceReference::parse`: combining `(...)` with `-p`/`--preset`, empty or
   duplicate preset lists, or a version with `--commit` are refused), then open the library at `HEAD` (`open_library`).
2. `Planner::plan` (`apply/planner.rs`) calls `plan_applying_to` with `PinnedApply` carrying the ordered `presets` and
   `--var` passed exclusively as `instance_values` (not project-wide `values`; a later one wins, while applying a draft
   with no template passes `--var` as project-wide `values`, `draft.md`), where the core chooses the pin (`choose_pin`:
   latest release, version, or commit; never-released refused naming `--commit`) with source `local`; the pin and its
   refusals: `pins.md`. The project is `ProjectDir::new(".")` after `-C`, with `ProjectBuiltins::of_folder` of the
   current directory. Every `ApplyError` becomes exit 1 with the core's escaped message.
3. `--yes <id>` is compared with `plan.id()` before anything is printed; a mismatch is exit 1.
4. The review: `review.rs` for people, `porcelain::apply_plan` for scripts (`plan`, `change`, `mark`, `warning`). A
   template added to a project's templates (`Applying::Added`, TSK-154) is an `UpdatePlan`: `added.rs` for people (the
   templates of the whole, `CONFLICT`s; the conflict lines are `update/review/conflicts.rs`'s), `porcelain::update_plan`
   for scripts; the written apply exits 2 when it leaves conflicts, as an update. `applied.rs` (`AppliedPlan`) picks per
   plan; `Session::run` is the same for both.
5. `--dry-run` stops here (exit 0; `session::print_dry_run`, shared with the draft's apply). Otherwise the
   question (`question.rs`, asked through the shared loop in `commands/confirmation.rs`), unless `--yes` matched.
6. After a `y`, the plan is made again and its identifier compared: a file edited while the question waited is
   never overwritten unseen (exit 1). `--yes` skips this, as it just compared.
7. `ProjectFiles::write_all(plan.write_plan())`; a `ProjectError` is printed as it is (it says whether anything was left
   changed, `../../core/history/project-files/write-refusals.md`). Steps 3 and 6 are `Confirmation::check_same_plan` and
   `agreed_when_asked` (`commands/confirmation.rs`, with `Identified`); step 7 and the question's wrapper `agreed` are
   `apply/session.rs`. All are shared with `update` and `unapply` (`../unapply-command/README.md`).
8. The project is registered under the bare template name (`registry::Registration`: read before the question, saved
   after the write; `../update-all/README.md`). Reviews, written lines and porcelain emit the canonical instance label
   (`template` or `template(p1,p2)`). The written summary is printed whatever the save gives, then a save error is
   returned (exit 1): the files are written, so the output says so.

## Decisions
The review's marks and words, the question's streams and answers, and the `d` diff: `review.md`. `ctxm apply` with no
template (the project's draft): `draft.md`. A template added keeps the pins of the others, so the review says
`all at commit <c>` only when every template is a commit pin at that commit, else `each at its pin (...)` (`added.rs`,
`pins_told`). How pins are written: `pins.md`. A map of where plans, identifiers, stale plans and risky marks are
described: `plans-and-questions.md`. The clash warning every review prints (after the heading, before the files; `clash`
records in porcelain): `../output-and-exit-codes/clash-warning.md`.

## Tests
`tests.md`.
