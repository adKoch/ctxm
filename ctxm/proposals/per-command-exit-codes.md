# per-command-exit-codes
Proposed by: foundation-worker, task `REQ-010-3H-template-release` (submission, 2026-11-27).

Proposed: each command's `--help` lists the exit codes it can give (`.claude/rules/cli.md` 12), from `exit.rs`'s table; today only `ctxm --help` does.
# per-command-exit-lines
Proposed by: problem-solver, task `REQ-010-3I-library-status-cli` (fix round 1, 2026-11-27).

Proposed: a per-command exit-code line built from `exit.rs` (for example `exit::help_for(&[Ok, Error])` as a subcommand's `after_help`), because every command's help that names its exit codes writes them by hand, outside the one source cli rule 1 asks for. (Joins `per-command-exit-codes`.)
