---
covers: [crates/cli/src/commands/template/arguments.rs, crates/cli/src/commands/template/release.rs, crates/cli/src/commands/template/release/**, crates/cli/src/porcelain/release.rs, crates/cli/src/porcelain/mode.rs, tests/e2e/tests/cli_template_release*.rs]
reviewed: 2026-11-29
---
# Extending `ctxm template release`

Where to start reading the command, the pattern it sets for a command that writes the library from a reviewed plan, and
how to add a refusal; adding a record and what must not change are on `changing.md`.

## Reading order
1. `crates/cli/src/commands/template/arguments.rs`: `TemplateReleaseArguments`, kept beside the command as
   `ctxm draft`'s are.
2. `crates/cli/src/commands/template/release.rs`: `run`, then `Releasing::run`, which holds the whole flow, then `plan`,
   `store` and `refused`.
3. `release/review.rs`, `release/question.rs`, in call order; the `Confirmation` is the shared one
   (`commands/confirmation.rs`).
4. `crates/cli/src/porcelain/release.rs`: the records and `released_mode`; `porcelain/mode.rs`: `FileMode`, the mode
   words every review shares.
5. The tests, `tests/e2e/tests/cli_template_release.rs`, `cli_template_release_refusals.rs`,
   `cli_template_release_streams.rs`, `cli_template_release_marks.rs`; each opens with the break it catches.

## The pattern
For a command that writes the library from a plan the owner reviews:
- A struct named for the step (`Releasing`) holds the opened adapter, the arguments and the output. Its `run` decides
  and delegates, in this order: plan, `--yes` check, review, dry run, agreement, store.
- `plan()` is the one core call. It is called again after a `y` with the same adapter, and the identifiers are compared.
- `Confirmation` (shared, `commands/confirmation.rs`: `check_same_plan` before the review is printed,
  `agreed_when_asked(plan, plan_again, ask)`) names the command to run again in its refusals (`command_line`) and shows
  a `--yes` identifier cut and escaped.
- `review.rs` prints from one plan: `print` (records or lines), `print_dry_run`, `print_released`. The records live in
  `porcelain/<command>.rs`; a classifying word is decided once (`released_mode`, giving a shared `FileMode`) and both
  outputs match on it.
- What can run code is the core's: each `ReviewedFile` carries its `CodeMark`s (target and `CodeRisk`). The review
  prints apply's `code_mark` and `code_running_count`, the `d` diff the mark above each file's diff, porcelain a `mark`
  per `CodeMark`.
- The core's and the store's refusals are their own `Display`, through one `refused`. The CLI words three lines itself,
  each naming the command to run again: the two stale plans (`--yes` for another plan, the library changed while the
  question was asked) in `Confirmation`, and a store write that failed (`ReleaseError::Write(WriteError::Failed)`:
  nothing was released, what to do) in `store_refused`.

## Adding a refusal
1. It belongs to the plan (`ReleasePlanError`, `../../../core/library/versions/releasing/extending.md`) or to the store
   (`ReleaseError`); the CLI prints it unchanged, so no CLI code changes.
2. A binary test in `cli_template_release_refusals.rs`: `assert_refused(&sandbox, arguments, reason)` answers `y`,
   checks exit 1, one `error:` line holding `reason`, and the library folder byte for byte. A case about what the
   process is given (stdin and its timing, stdout, an argument's bytes, the environment) goes in
   `cli_template_release_streams.rs`, with `command_ending_with_os_argument`, `answered` (`apply_sandbox`), and
   `read_until` for a change made while the question waits.
3. Its words in the refusal paragraph of `docs/cli.md`.

**Worked example:** the name the library cannot use beside a tag that is no release (`NameRefusal::BesideTag`, from 3G).
No CLI code: `refused` prints the store's line. The test
`a_name_the_library_cannot_use_in_a_release_is_refused_naming_it_and_why` adds a lightweight tag `group` beside the
template `group/inner` and expects `it would sit beside the tag `group``; `docs/cli.md` names `group/inner@1.0` beside a
tag `group`.
