---
covers: [crates/cli/src/commands/template/arguments.rs, crates/cli/src/commands/template/release.rs, crates/cli/src/commands/template/release/**, crates/cli/src/porcelain/release.rs, crates/cli/src/porcelain/release/**, crates/cli/src/porcelain/mode.rs, tests/e2e/tests/cli_template_release*.rs]
reviewed: 2026-11-27
---
# `ctxm template release`

The command that releases a local template at the version the owner names: the core plans the release, the CLI shows the
review and asks, and the git library commits and tags it, all or nothing (REQ-010 §2.2, §3, A1.1, A1.5; behaviour
`release-template`).

- **Rule (REQ-010 A1.5):** a release with no change is refused with exit code 1: nothing written, one `error:` line
  saying there is nothing to release.

The core's rules for a release (the review since the latest version, a version that exists refused, links written as
versions) are on `../../../core/library/versions/releasing/README.md`; the store's (one commit and one tag, a tag never
moved) on `../../../core/library/versions/port/writes.md`. What the owner sees, and the records: `docs/cli.md`
(`ctxm template release`, `--porcelain` format).

| Item | What it covers |
|---|---|
| `extending.md` | The reading order, the pattern, adding a refusal |
| `changing.md` | Adding a field or a record, what must not change |
| `review-and-records.md` | How a file is named and marked (its executable bit, what can run code), what the release reads |

## The flow (`commands/template/release.rs`, `Releasing::run`)
1. `open_library`, then `plan_release` over `Library::of(&GitLibrary)`, read at the commit the library was opened at. A
   `ReleasePlanError` is printed as the core words it.
2. `Confirmation::check_same_plan` (shared, in `commands/confirmation.rs`): a `--yes` identifier is compared with the
   plan's before the review is printed (after the `library` record, under `--porcelain`).
3. `review::print`: the review's lines with their `!! CAN RUN CODE` marks and count, or the `release`, `release-file`
   and `mark` records.
4. `--dry-run`: apply's `dry_run_hint`, exit 0.
5. `Confirmation::agreed_when_asked`: `--yes` agrees already; otherwise `release/question.rs` asks through the shared
   `confirmation::asked`. After a `y` the plan is made again with the same `GitLibrary`: its content stays at the opened
   commit, but its releases are read as they are now, so a version tagged meanwhile gives another identifier and is
   refused. A commit meanwhile is refused by the store (`Stale`).
6. `ReleaseWriter::store_release(plan.release())`, then `Released <name>@<version> at commit <c>.` or the `released`
   record.

A `ReleaseError` is printed through its own `Display`, by one function (`refused`): `UnusableName` names the release and
its `NameRefusal` (`ReferenceRules`, `BesideRelease`, `BesideTag`); `Unfinished` names the tag or `template.toml` left
and how to remove it, and never says nothing was written (`../../../core/library/versions/port/write-refusals.md`). A
write git could not do (`WriteError::Failed`) leaves no commit and no tag, so `store_refused` adds that nothing was
released and to run the command again once git's reason is fixed. Exit codes: 0 released or a dry run, 1 every refusal
(`Unfinished` too), 3 not confirmed; no new code (`../../output-and-exit-codes/README.md`).

Tests: `tests/e2e/tests/cli_template_release.rs` (the acceptance, the dry run and `--yes`, `d`, the records),
`cli_template_release_refusals.rs` (each refusal: exit 1, one `error:` line, the library byte for byte),
`cli_template_release_streams.rs` (argument bytes, stdin, a closed pipe, a stdout not open, a pipe for stderr, a version
tagged while the question waits), `cli_template_release_marks.rs` (what can run code);
`crates/cli/src/porcelain/release/tests.rs` (`cleared`, a removed file's mark).
