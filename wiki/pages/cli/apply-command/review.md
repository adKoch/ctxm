---
covers: [crates/cli/src/commands/apply/**, crates/cli/src/commands/update/review.rs, crates/cli/src/environment.rs, crates/core/src/words.rs]
reviewed: 2026-11-28
---
# The apply's review and question: decisions

Decisions on the review and the question of `ctxm apply` (the flow: `README.md`).

- A review's lines, in order: the heading; an update's pin lines or the draft's setup and library move; the clash
  warning (`../output-and-exit-codes/clash-warning.md`); each file with its marks, warnings and note; the conflicts;
  "No file will be managed" (an apply's); the count of changes that can run code; `plan <identifier>`. Notices
  (`update --all`'s working tree) and the question follow.
- The review and the question work on any `ReviewedFile` (`apply/reviewed.rs`), so `update` shares them
  (`../update-command/README.md`); the words stay the apply's.
- Marks follow `ApplyPlan::code_running_changes`: only created or modified files get `!! CAN RUN CODE`, so the
  marks and the count agree. An unchanged file with a risk is not marked (nothing about it changes).
- Words for the change kinds and risk reasons are the core's `ChangeKind::name` and `CodeRisk::name`
  (`crates/core/src/words.rs`, TSK-047, shared with the API); the review and porcelain both use them and `marks`.
  A `warning` record carries a fixed word per `WarningKind` (`WarningKind::name`: `exists`, `no-merge-type`,
  `<existing|fragment>-<invalid-toml|invalid-json|not-utf8>`); the core's sentence (`Display`) is only in the
  review. A new kind fails to compile until it has a word; `docs/cli.md` and the contract's `Warning` must list it
  too (TSK-037; the JSON words since TSK-108, `tests/e2e/tests/cli_apply_json.rs` shows both forms).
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
