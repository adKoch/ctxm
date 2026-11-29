---
covers: [crates/cli/src/usage.rs, crates/cli/src/usage/**, tests/e2e/tests/cli_usage_refusals.rs]
reviewed: 2026-11-29
---
# The usage line

The one `error:` line a command line ctxm cannot understand gets, and the help it points to (`docs/cli.md`, Exit codes).

`usage.rs` turns what clap says of a command line it cannot understand into one `CliError::NotUnderstood`, printed by
`Output::report_error`: clap's statement (the lines before its tip and usage blocks, joined; a line ending in `:` is
followed by a space, so `... not provided: <VERSION>` reads whole), escaped and cut after 300 printed characters
(`ctxm_core::library::escaped_within` counts the escapes), then `` ; see `ctxm <command> --help` ``, exit 1, nothing
written. `usage/command_path.rs` finds the command in ctxm's own clap tree, skipping an option's separate value and
stopping at the first word clap refused: a word that names none of the subcommands its command needs, or an option its
command does not take (a bare `-` and a `--` too), so no typed word reaches the hint and `ctxm drfat show` points to
`ctxm --help`. `--help` and `--version` are clap's own words; a command with subcommands given nothing after its name
prints its help on stderr, exit 1, but one followed by a global option and no subcommand (`ctxm -C <dir>`,
`ctxm draft --porcelain`) gets the one-line refusal, as `docs/cli.md` says.


Tests: `cli_usage_refusals.rs` and `usage/tests.rs`.
