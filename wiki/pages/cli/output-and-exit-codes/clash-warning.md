---
covers: [crates/cli/src/commands/clashes.rs, crates/cli/src/porcelain/versions.rs, crates/cli/src/usage.rs, tests/e2e/tests/cli_plan_clashes*.rs, tests/e2e/tests/cli_usage_refusals.rs, tests/e2e/src/two_versions.rs]
reviewed: 2026-11-28
---
# The clash warning in reviews, and the usage line

Where the CLI prints two versions of one template writing one entry (REQ-010 d; behaviour `use-two-versions`), and the one line a command line it cannot understand gets.

- **Rule (REQ-010 d):** every review of a project's templates warns of the clashes the plan reads, as `ctxm status` does: `apply` of a first template, an added one or the draft, `draft show`, `update` in every form (up to date too; `--all` per project) and `unapply --template` of one of several.
- **Rule (main, on the owner's delegation of 0.8's decisions; `ctxm/plans/v0.8.md`, "Main's answers", 3):** the warning informs and never decides: clashes that could not be read give one `note: version clashes left out: <why>` on stderr and the plan, the question and the exit code are as they were.
- **Rule (main, "4P r1"):** a command matches `PlanClashes` (`Read`, `Unread`); no helper reads "not read" as "no clash".

## One place
`commands/clashes.rs` is the human form: `group_lines` (the `warning:` headline of a `ClashGroup`, its entries indented), `lines` (a plan's groups; none when unread), `note_unread` (the stderr note, its reason on one line, `error::one_line`). `ctxm status` prints through `group_lines` too. The record is `porcelain::clash` (one group) and `porcelain::plan_clashes` (a plan's groups, none when unread).

## Where it prints
- The review's `lines` put the human warning after the heading (and the pin or setup lines) and before the file list: `apply/review.rs`, `apply/added.rs`, `apply/drafted/review.rs`, `update/review.rs` (also `up_to_date`), `unapply/taking_out/review.rs`, and `draft/printed.rs` for `draft show` (not `<file>` or `--out`, whose stdout is a file).
- Porcelain: the `clash` records follow the `plan` (or `draft` and `draft-*`, or `up-to-date`) records and precede the `change` or `conflict` records: `porcelain/plan.rs`, `porcelain/draft.rs`, `commands/update.rs` (`up_to_date_records`).
- The note is written by the command that prints the review, once (`Session::run` in `apply.rs`, `apply/drafted.rs` and `update.rs`, `taking_out.rs`, `draft/printed.rs`); `AppliedPlan::clashes` gives `apply.rs` the plan's.

## The usage line
`usage.rs` prints what clap says of a command line it cannot understand as one line: `error: <its first line, escaped and cut after 200 characters>; see `ctxm --help``, exit 1, nothing written; `--help` and `--version` are clap's own words. clap quotes the stray argument or value, so it is outside text (cli rules 5 and 6).

## Tests
`cli_plan_clashes.rs` (first, added, `--yes`, update with and without news, `unapply --template`, `update --all`), `cli_plan_clashes_draft.rs`, `cli_plan_clashes_remedy.rs` (the remedy in the human and `clash` forms; clashes unread), on the fixture `ctxm_e2e::two_versions` that `cli_status_versions.rs` uses too; `cli_usage_refusals.rs` and `usage/tests.rs`.
