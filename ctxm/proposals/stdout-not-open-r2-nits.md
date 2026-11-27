# stdout-not-open-r2-nits
Proposed by: inspector, task `v0.8-closed-stdout` (inspection r2, 2026-11-27; placed by main).

- `crates/cli/src/reviewed_run.rs:42-69` `of` is 26 lines with no reason line; split the `update` arm or add the reason.
- `pub enum ReviewedRun` has no doc comment.
- `output/not_open/tests.rs:13-17` has no `catches:` line and no break it can catch: name one or drop it.
- `docs/cli.md:370` "refused unless it passes `--yes`" is untrue for `update --all`.
- `tests/e2e/src/apply_sandbox.rs:105` a doc comment over 100 columns.
