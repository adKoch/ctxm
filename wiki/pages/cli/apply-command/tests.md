---
covers: [tests/e2e/tests/cli_apply*.rs, tests/e2e/tests/cli_plan_clashes*.rs, tests/e2e/tests/cli_yes_identifier_refusals.rs, crates/cli/src/commands/confirmation/tests.rs, crates/cli/src/commands/apply/review/tests.rs]
reviewed: 2026-11-28
---
# The tests of `ctxm apply`

Which tests cover the apply, its confirmation and its review (the flow: `README.md`).

Unit: `commands/confirmation/tests.rs` (the answers), `commands/apply/review/tests.rs`, `question/tests.rs` (on
`PlannedFile` values: an `ApplyPlan` can only come from `plan_applying_to`), `porcelain/tests.rs`,
`environment/tests.rs`. E2e: `cli_apply.rs`, `cli_apply_refusals.rs`, `cli_apply_json.rs` (TSK-108:
`template add --merge-type json-override`, the invalid JSON warning in the review and porcelain), `cli_apply_adds.rs`
(TSK-154: a second template joins; the added review and the plan of a whole cannot be built in a unit test, as an
`UpdatePlan` only comes from the core) and `cli_yes_identifier_refusals.rs` (a hostile or non-UTF-8 `--yes`, cut and
escaped, for apply, the draft's apply, update, unapply and release), `cli_plan_clashes*.rs` (the clash warning,
`../output-and-exit-codes/clash-warning.md`) and `cli_apply_registry.rs` (a read-only registry folder;
`answering_without_home`: no HOME, only `CTXM_LIBRARY` and `XDG_CONFIG_HOME`) use `ctxm_e2e::apply_sandbox`, which wraps
`ctxm_e2e::cli_sandbox` with a temporary library (`LibraryRepo`) and runs `ctxm -C <project>` with piped stdin;
`Sandbox::run`'s `output()` gives the binary a null stdin, so the question always reads end of input there.
