# docs-followups-r2-nits

Proposed by: inspector, task v0.8-docs-files-followups (inspection r2). Four nits and two Docs lines, nothing blocking; quoted verbatim.

## Findings

1. **`crates/cli/src/usage/tests.rs:97-98` (nit): the `update --var show --nope` assertion cannot fail for what its `catches:` line names.**
   - `update` has no subcommands, so once the walk is in it the path is `ctxm update` whether `--var` is read as known, unknown, or its value is not skipped.
   - Every long option with a value belongs to a leaf command; the commands with subcommands take only `-C` and `--porcelain`.
   - So no line's hint depends on the long-value branch of `takes_separate_value` (`command_path.rs:158`) or on a command's own options in `options_of` (`:105`).
   - The first assertion (`:82-96`) does catch the other two cases the line names.

2. **`crates/cli/src/usage/command_path.rs:24-26`, `:156-163` (nit, not judged without running): an option-like word after an option that takes a value is skipped as its value, though clap refuses there.**
   - `ctxm -C --nope show x`, `ctxm -C --porcelain show x` and `ctxm -C --help show` are refused at the root (`-C` has no value, or the option is unknown).
   - The walk skips the word and enters `show`, so the hint is `ctxm show --help`.
   - `docs/cli.md:549-552` and the doc comment at `:13` promise the command reached before the word refused. The old walk did the same; the fix did not introduce it.

3. **`crates/cli/src/usage/command_path.rs:54-55`, `:137-146` (nit, not judged without running): a bare `-` is passed as a known option.**
   - `knows_letters` of no letters is true, so `ctxm - show x` gives `ctxm show --help`.
   - clap reads `-` as a plain word and refuses it at the root as no subcommand.

4. **`crates/cli/src/usage/command_path.rs:107-112` (nit): the `--help` and `--version` entries change no hint, and no test reaches them.**
   - clap answers a line as help or version the moment it accepts one of these flags, so no refused line has the walk meet one as a known flag before a subcommand.
   - With the entries removed the walk would stop at the flag, and every refused line would get the same hint.
   - The one refused line that holds `--help` before a subcommand is finding 2's, where it is skipped as a value.

Docs: wrong `wiki/pages/cli/output-and-exit-codes/clash-warning.md:23` — the walk also stops at an option its command does not take; and "except that `ctxm` given only global options" is narrower than `docs/cli.md:552-555` (any command followed by a global option and no subcommand).
Docs: wrong `docs/cli.md:549-552` — "the last command the line reached before the word refused" does not hold for an option-like word right after `-C`, nor for a bare `-` (findings 2 and 3), while the walk stays as it is.
