# clap-usage-one-line
Proposed by: foundation-worker, task `REQ-010-3H-template-release` (submission, 2026-11-27).

Proposed: usage errors from clap as one `error:` line (`.claude/rules/cli.md` 6), because today a usage error (a non-UTF-8 argument, `--dry-run` with `--yes`) prints the usage block after it, for every command.
