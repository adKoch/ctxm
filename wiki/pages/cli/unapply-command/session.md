---
covers: [crates/cli/src/commands/apply/session.rs, crates/cli/src/commands/confirmation.rs, crates/cli/src/commands/unapply/session.rs]
reviewed: 2026-11-29
---
# The shared session of apply, update and unapply

The steps after planning that the three commands run once: `README.md` is the unapply flow, `../apply-command/README.md` the apply's.

## The types and the steps
`ReviewedPlan` (`files`, `write_plan`, and `id` from `Identified`, `commands/confirmation.rs`; implemented for `ApplyPlan` there, `UpdatePlan` in `update.rs`,
`UnapplyPlan` in `unapply/review.rs`) and, in `commands/confirmation.rs`, `Confirmation { command, inputs,
changed_while_asked, yes }` (any `Identified` plan, the release's too), its question loop `asked` and
`say_aborted`: `check_same_plan` (the `--yes`
refusal names what can change: `LIBRARY_INPUTS` for apply and update, "the project's files" for unapply),
`agreed_when_asked` (question, then the plan made again and compared); `apply/session.rs` adds `agreed` (the
question about the plan's files) and `write`. `apply`, `update` and `unapply` all go
through it, so a change to these steps reaches the three commands; their messages are the same words with the
command's name. In `unapply`, `Asked` (arguments, environment, output) holds what both paths share: the
confirmation, the dry-run hint, printing.

`unapply/session.rs` runs these steps once for both paths (TSK-168): `session::run` over the trait `Unapplying`,
implemented by `Unapply` (`UnapplyPlan`, exit 0) and `TakingOut` (`UpdatePlan`, exit 2 with conflicts).

