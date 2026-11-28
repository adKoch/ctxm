---
covers: [crates/cli/src/commands/apply.rs, crates/cli/src/commands/named.rs, crates/cli/src/commands/apply/planner.rs, crates/cli/src/commands/apply/**, crates/cli/src/environment.rs, tests/e2e/tests/cli_apply*.rs]
reviewed: 2026-11-28
---
# `ctxm apply`

Built in TSK-031 (ADR-008, ADR-014 §3). User-facing description: `docs/cli.md`. The review step's rules:
`../../core/history/update-and-unapply.md`; what the plan holds: `../../core/history/plans/apply/README.md`.

## Flow (`commands/apply.rs`)
1. Read `<template>[@<version>] [--commit]` (`commands/named.rs`, the reader `draft add` and `update` use too: a version with a commit is refused), then open the library at `HEAD` (`open_library`).
2. `Planner::plan` (`apply/planner.rs`) calls `plan_applying_to`, where the core chooses the pin (`choose_pin`: the latest release, a version, or a commit; a template never released is refused naming `--commit`) and reads the unreleased parts at the library's current commit, with source `local`; the pin and its refusals: `pins.md`. The plan takes the `--var` values (a later one wins; with no template they join the draft's, `draft.md`), the project
   `ProjectDir::new(".")` after `-C`, and `ProjectBuiltins::of_folder` of the current directory (name: its last segment;
   both lossy for a non-UTF-8 path). Every `ApplyError` becomes exit 1 with the core's escaped message.
3. `--yes <id>` is compared with `plan.id()` before anything is printed; a mismatch is exit 1.
4. The review: `review.rs` for people, `porcelain::apply_plan` for scripts (`plan`, `change`, `mark`, `warning`).
   A template added to a project's templates (`Applying::Added`, TSK-154) is an `UpdatePlan`: `added.rs` for
   people (the templates of the whole, `CONFLICT`s; the conflict lines are `update/review/conflicts.rs`'s), `porcelain::update_plan` for scripts; the written apply
   exits 2 when it leaves conflicts, as an update. `applied.rs` (`AppliedPlan`) picks per plan; `Session::run`
   is the same for both.
5. `--dry-run` stops here (exit 0; `session::print_dry_run`, shared with the draft's apply). Otherwise the
   question (`question.rs`, asked through the shared loop in `commands/confirmation.rs`), unless `--yes` matched.
6. After a `y`, the plan is made again and its identifier compared: a file edited while the question waited is
   never overwritten unseen (exit 1). `--yes` skips this, as it just compared.
7. `ProjectFiles::write_all(plan.write_plan())`; a `ProjectError` is printed as it is (it says whether anything was
   left changed, `../../core/history/project-files/write-refusals.md`). Steps 3, 6 and 7 are `apply/session.rs`, shared with
   `update` and `unapply` (`../unapply-command/README.md`).
8. The project is registered under the template (`registry::Registration`: read before the question, saved after
   the write; `../update-all/README.md`). The written summary is printed whatever the save gives, then a save error
   is returned (exit 1): the files are written, so the output says so.

## Decisions
The review's marks and words, the question's streams and answers, and the `d` diff: `review.md`. `ctxm apply` with
no template (the project's draft): `draft.md`. A template added keeps the pins of the others, so the review says `all at commit <c>` only when every template is a commit pin at that commit, else `each at its pin (...)` (`added.rs`, `pins_told`). How pins are written: `pins.md`.
A map of where plans, identifiers, stale plans and risky marks are described: `plans-and-questions.md`.

## Tests
Unit: `commands/apply/review/tests.rs`, `question/tests.rs` (on `PlannedFile` values: an `ApplyPlan` can only come
from `plan_apply`), `porcelain/tests.rs`, `environment/tests.rs`. E2e: `cli_apply.rs`, `cli_apply_refusals.rs`,
`cli_apply_json.rs` (TSK-108: `template add --merge-type json-override`, the invalid JSON warning in the review and
porcelain), `cli_apply_adds.rs` (TSK-154: a second template joins; the added review and the plan of a whole cannot
be built in a unit test, as an `UpdatePlan` only comes from the core) and `cli_apply_registry.rs` (a read-only registry folder; `answering_without_home`: no HOME, only `CTXM_LIBRARY` and
`XDG_CONFIG_HOME`) use `ctxm_e2e::apply_sandbox`, which wraps `ctxm_e2e::cli_sandbox` with a temporary library
(`LibraryRepo`) and runs `ctxm -C <project>` with piped stdin; `Sandbox::run`'s `output()` gives the binary a null
stdin, so the question always reads end of input there.
