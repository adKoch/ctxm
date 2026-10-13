---
covers: [crates/cli/src/commands/apply.rs, crates/cli/src/commands/apply/**, crates/cli/src/environment.rs, tests/e2e/tests/cli_apply*.rs]
reviewed: 2026-10-13
---
# `ctxm apply`

Built in TSK-031 (ADR-008, ADR-014 §3). User-facing description: `docs/cli.md`. The review step's rules:
`../core/history/update-and-unapply.md`; what the plan holds: `../core/history/plans/apply-plan.md`.

## Flow (`commands/apply.rs`)
1. Open the library at `HEAD` (`open_library`); the pin is `(local, library.commit())`.
2. `Planner::plan` calls `plan_apply` with the `--var` values (a later one wins), the project
   `ProjectDir::new(".")` after `-C`, and `ProjectBuiltins::of_folder` of the current directory (name: its last segment;
   both lossy for a non-UTF-8 path). Every `ApplyError` becomes exit 1 with the core's escaped message.
3. `--yes <id>` is compared with `plan.id()` before anything is printed; a mismatch is exit 1.
4. The review: `review.rs` for people, `porcelain::apply_plan` for scripts (`plan`, `change`, `mark`, `warning`).
5. `--dry-run` stops here (exit 0). Otherwise the question (`question.rs`), unless `--yes` matched.
6. After a `y`, the plan is made again and its identifier compared: a file edited while the question waited is
   never overwritten unseen (exit 1). `--yes` skips this, as it just compared.
7. `ProjectFiles::write_all(plan.write_plan())`; a `ProjectError` is printed as it is (it says whether anything was
   left changed, `../core/history/write-refusals.md`). Steps 3, 6 and 7 are `apply/session.rs`, shared with
   `update` and `unapply` (`unapply-command.md`).
8. The project is registered under the template (`registry::Registration`: read before the question, saved after
   the write; `update-all-command.md`). The written summary is printed whatever the save gives, then a save error
   is returned (exit 1): the files are written, so the output says so.

## Decisions
- The review and the question work on any `ReviewedFile` (`apply/reviewed.rs`), so `update` shares them
  (`update-command.md`); the words stay the apply's.
- Marks follow `ApplyPlan::code_running_changes`: only created or modified files get `!! CAN RUN CODE`, so the
  marks and the count agree. An unchanged file with a risk is not marked (nothing about it changes).
- Words for the change kinds and risk reasons are the core's `ChangeKind::name` and `CodeRisk::name`
  (`crates/core/src/words.rs`, TSK-047, shared with the API); the review and porcelain both use them and `marks`. A `warning` record carries a fixed word per `WarningKind` (`WarningKind::name`:
  `exists`, `no-merge-type`, `<existing|fragment>-<invalid-toml|not-utf8>`); the core's sentence (`Display`) is only
  in the review. A new kind fails to compile until it has a word and `docs/cli.md`
  lists it (TSK-037).
- "No file will be managed" asks the plan's history (`plan.history()`, no file of this template), not the
  `Skip` changes: what is managed is the core's decision (TSK-037). Unit tests build a `History` for it.
- The question and `Aborted: nothing was written.` go to stderr with `--porcelain` too; stdout stays records (or
  diff lines after `d`). When stdin is not a terminal, a line break is written after each answer, as a terminal
  would echo one.
- Answers are read by `environment::read_answer` from any `BufRead` (tests use `&[u8]`): one line, `\n` removed,
  invalid UTF-8 replaced. `y`/`yes` and `d` compare trimmed and lowercased; everything else is No.
- The `d` diff is the core's `status::ChangeSides::diff` (the API's reviews use it too): `local_diff` with
  `rendered` = the file before (empty when created) and the planned content as current; for a created file the old
  name becomes `/dev/null`, as `ctxm diff` prints a deleted one.
  An executable-bit-only change has an empty diff; the review's `EXECUTABLE` shows it.

## Tests
Unit: `commands/apply/review/tests.rs`, `question/tests.rs` (on `PlannedFile` values: an `ApplyPlan` can only come
from `plan_apply`), `porcelain/tests.rs`, `environment/tests.rs`. E2e: `cli_apply.rs`, `cli_apply_refusals.rs` and
`cli_apply_registry.rs` (a read-only registry folder; `answering_without_home`: no HOME, only `CTXM_LIBRARY` and
`XDG_CONFIG_HOME`) use `ctxm_e2e::apply_sandbox`, which wraps `ctxm_e2e::cli_sandbox` with a temporary library
(`LibraryRepo`) and runs `ctxm -C <project>` with piped stdin; `Sandbox::run`'s `output()` gives the binary a null
stdin, so the question always reads end of input there.
