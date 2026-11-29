---
covers: [crates/cli/src/commands/clashes.rs, crates/cli/src/commands/clashes/**, crates/cli/src/commands/update/turn.rs, crates/cli/src/porcelain/versions.rs, crates/cli/src/usage.rs, crates/cli/src/usage/**, tests/e2e/tests/cli_plan_clashes*.rs, tests/e2e/tests/cli_usage_refusals.rs, tests/e2e/src/two_versions.rs]
reviewed: 2026-11-28
---
# The clash warning in reviews, and the usage line

Where the CLI prints two versions of one template writing one entry (REQ-010 d; behaviour `use-two-versions`), and the one line a command line it cannot understand gets.

- **Rule (REQ-010 d):** every review of a project's templates warns of the clashes the plan reads, as `ctxm status` does: `apply` of a first template, an added one or the draft, `draft show` (also `--out`), `update` in every form (up to date too; `--all` per project) and `unapply --template` of one of several.
- **Rule (main, on the owner's delegation of 0.8's decisions; `ctxm/plans/v0.8.md`, "Main's answers", 3):** the warning informs and never decides: clashes that could not be read give one `note: version clashes left out: <why>` on stderr and the plan, the question and the exit code are as they were.
- **Rule (main, "4P r1"):** a command matches `PlanClashes` (`Read`, `Unread`); no helper reads "not read" as "no clash".
- **Rule (main, "4Q r1"):** the `clash` records sit at a place fixed per review (`docs/cli.md`, the `clash` row): in most reviews after the records 0.7 documented before the files and before the files' own; in `draft show` after every `draft-file`, and in an up-to-date update after the `conflict` records.

## One place
`commands/clashes.rs` is the human form: `group_lines` (a `ClashGroup`'s `warning:` headline, its entries indented), `lines` (a plan's groups; none when unread), `unread_note` (the note, its reason on one line and cut, `error::note_reason`; naming the project in `update --all`) and `note_unread`, which writes it. `update/turn.rs` carries the project of an `--all` turn to the note. `ctxm status` prints through `group_lines` too. The record is `porcelain::clash` (one group) and `porcelain::plan_clashes` (a plan's groups, none when unread).

## Where it prints
- Human: after the heading (and the pin or setup lines), before the file list: `apply/review.rs`, `apply/added.rs`, `apply/drafted/review.rs`, `update/review.rs` (also `up_to_date`), `unapply/taking_out/review.rs`, `draft/printed.rs` (`draft show`), and after the summary of `draft/out.rs` (`--out`). `draft show <file>` prints only the file.
- Porcelain: after `plan` and an update's downgrade `mark`s (`porcelain/plan.rs`), after the draft apply's `draft-*` records (`porcelain/draft.rs`), after the `conflict`s of `porcelain::up_to_date_plan`, last in `draft show` (`draft/printed.rs`), after `draft-out`.
- The note comes once, from the function that prints it: before the review in `Session::run` in `apply.rs` and `apply/drafted.rs`, `print_review` and `print_up_to_date` in `update.rs`, `print_review` in `unapply/taking_out.rs`, `draft/printed.rs::preview`; in `draft/out.rs::write`, after the files are written and before the summary.

## The usage line
`usage.rs` turns what clap says of a command line it cannot understand into one `CliError::NotUnderstood`, printed by `Output::report_error`: clap's statement (the lines before its tip and usage blocks, joined; a line ending in `:` is followed by a space, so `... not provided: <VERSION>` reads whole), escaped and cut after 300 printed characters (`ctxm_core::library::escaped_within` counts the escapes), then `` ; see `ctxm <command> --help` ``, exit 1, nothing written. `usage/command_path.rs` finds the command in ctxm's own clap tree, skipping an option's separate value and stopping at the first word that names none of the subcommands its command needs, so no typed word reaches the hint and `ctxm drfat show` points to `ctxm --help`. `--help` and `--version` are clap's own words; a missing subcommand prints that command's help on stderr, exit 1, except that `ctxm` given only global options (`-C <dir>`, `--porcelain`) gets the one-line refusal.

## Tests
`cli_plan_clashes.rs` (first, added, `--yes`, update, `unapply --template`, `update --all`), `cli_plan_clashes_order.rs` (each record order), `cli_plan_clashes_draft.rs` (with `--out`), `cli_plan_clashes_remedy.rs` and `cli_plan_clashes_unread.rs` (clashes unread), on the fixture `ctxm_e2e::two_versions` that `cli_status_versions.rs` uses too; `commands/clashes/tests.rs`; `cli_usage_refusals.rs` and `usage/tests.rs`.
