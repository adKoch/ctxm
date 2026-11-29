# v0.8-cli-followups inspection r1 nits

Proposed by: inspector, task v0.8-cli-followups (inspection r1). Nine nits, nothing blocking; quoted verbatim.

## Findings

**1. `crates/cli/src/config.rs:13-14`, `:104-111` (nit): a chain of exactly 40 links is refused, though the comment and report 1 say 40 are followed.**
- The loop makes 40 `read_link` calls, and the call that finds the end of the chain is one of them. So at most 39 links are followed.
- Linux follows 40. Every command reads such a config, and `ctxm config library` prints it, but `ctxm config library <path>` answers `too many symbolic links`.
- Nothing is written. No test covers the bound (39 accepted, 40 or 41 refused).

**2. `crates/cli/src/config/tests/files.rs:85-96` (nit): the loop test cannot catch what its `catches:` line names.**
- `write_library` reads the file first, so the kernel's own loop error returns as `cannot read …` before `content_path` runs.
- The test would pass with the bound removed. Report 1 says it passes on ddbc6dd5 too.
- Outside a race, the `too many symbolic links` branch is reached only by finding 1's chain of 40.
- The docs promise only "refused", which holds.

**3. `crates/cli/src/usage/command_path.rs:26` with `docs/cli.md:513` (nit): the hint walks on past an unknown option.**
- `ctxm --nope show x` is refused at `--nope`, at the root. The walk skips it, finds `show`, and the hint reads ``see `ctxm show --help` ``. `ctxm draft --nope show` behaves the same way.
- The docs promise "the last command the line reached before the word refused".
- This is as on main, not a regression. But the ruling ("stops at the first word clap refused") is met for plain words only.

**4. `crates/cli/src/usage/command_path.rs:19`, `:26-34` (nit, a small regression): an option that is not UTF-8 now counts as a refused word.**
- `to_str()` gives `None` for `-C<bytes>` or `--dry-run=<bytes>`, so the `starts_with('-')` arm is missed and the walk breaks at any command that has subcommands.
- `ctxm -C$'\xff' apply --nope` is refused in `apply`, but the hint is `ctxm --help`. Main skipped such a word and named `ctxm apply --help`.
- The hint still holds only tree names.

**5. `docs/cli.md:514-516` and `wiki/pages/cli/output-and-exit-codes/clash-warning.md:23` (nit, not judged without running): "only `ctxm` given nothing but global options" gets the one-line refusal.**
- By clap's rule (help when the command received no argument at all), `ctxm draft --porcelain` and `ctxm template -C x` should also get the one-line refusal, with hint `ctxm draft --help`.
- If so, "only `ctxm`" is wrong for every command that has subcommands. Case 62 settles it.

**6. `docs/cli.md:32` with `crates/cli/src/config.rs:122-132` (nit): "refuses a file it may not write (read-only, or another user's)" is wider and narrower than the code.**
- Another user's file that this user can open for writing (group-writable) is not refused. It is replaced, and the new file belongs to the current user.
- A writable file in a folder the user cannot write is refused, because the staged file cannot be created. 0.7 wrote it in place. That comes from the ruled rename, but the row does not say it.
- The row is now one sentence of about 110 words with three nested parentheses. Other rows send detail to a section "(below)".

**7. `crates/cli/src/config/tests/files.rs:21-39` (nit): `a_read_only_config_is_refused_and_left_as_it_was` fails when the tests run as root.**
- Root may open a 0444 file for writing, so the write succeeds and the test's `unwrap_err` panics.
- It passes as an ordinary user and in the Nix build sandbox.

**8. `crates/cli/src/config.rs:114-120` (nit, not judged): `not_a_link` relies on `read_link` answering `InvalidInput` for a plain file.**
- That is Unix's EINVAL. On Windows the error is of another kind, so every rewrite of an existing config would be refused with `cannot read`.
- `docs/packaging.md:90` lists Windows builds as not yet made, so nothing breaks today.

**9. Small leftovers (nit).**
- `crates/cli/src/config/tests/files.rs:100-108`: the hard-link test does not check that no staged file is left; report 1 says every config test does.
- The link, read-only and hard-link cases are tested on `config::write_library` only. Their exit code and single `error:` line through the binary rest on report 1's probes (cli rule 14).
- `wiki/pages/cli/output-and-exit-codes/escaping.md:3`: the page was edited and `reviewed:` still says 2026-11-19. This is for the librarian's maintenance batch.

Also proposed by: problem-solver, v0.8-docs-files-followups: Proposed: decide nit 3 (the hint walks past an unknown option), with a test, because the docs and the ruling promise the word refused.
