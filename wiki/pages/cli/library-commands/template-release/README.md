---
covers: [crates/cli/src/cli/template.rs, crates/cli/src/commands/template/release.rs, crates/cli/src/commands/template/release/**, crates/cli/src/porcelain/release.rs, crates/cli/src/porcelain/release/**, tests/e2e/tests/cli_template_release*.rs]
reviewed: 2026-11-27
---
# `ctxm template release`

The command that releases a local template at the version the owner names: the core plans the release, the CLI shows the review and asks, and the git library commits and tags it, all or nothing (REQ-010 §2.2, §3, A1.1, A1.5; behaviour `release-template`).

- **Rule (REQ-010 A1.5):** a release with no change is refused with exit code 1: nothing written, one `error:` line saying there is nothing to release.

The core's rules for a release (the review since the latest version, a version that exists refused, links written as versions) are on `../../../core/library/versions/releasing/README.md`; the store's (one commit and one tag, a tag never moved) on `../../../core/library/versions/port/writes.md`. What the owner sees, and the records: `docs/cli.md` (`ctxm template release`, `--porcelain` format).

| Item | What it covers |
|---|---|
| `extending.md` | The reading order, the pattern, adding a refusal or a record, what must not change |

## The flow (`commands/template/release.rs`, `Releasing::run`)
1. `open_library`, then `plan_release` over `Library::of(&GitLibrary)`, read at the commit the library was opened at. A `ReleasePlanError` is printed as the core words it.
2. `Confirmation::check_same_plan`: a `--yes` identifier is compared with the plan's before anything is printed.
3. `review::print`: the review's lines, or the `release` and `release-file` records.
4. `--dry-run`: apply's `dry_run_hint`, exit 0.
5. `Confirmation::agreed`: `--yes` agrees already; otherwise `question::confirmed`. After a `y` the plan is made again with the same `GitLibrary`: its content stays at the opened commit, but its releases are read as they are now, so a version tagged meanwhile gives another identifier and is refused. A commit meanwhile is refused by the store (`Stale`).
6. `ReleaseWriter::store_release(plan.release())`, then `Released <name>@<version> at commit <c>.` or the `released` record.

A `ReleaseError` is printed through its own `Display`, by one function (`refused`): `UnusableName` names the release and its `NameRefusal` (`ReferenceRules`, `BesideRelease`, `BesideTag`); `Unfinished` names the tag or `template.toml` left and how to remove it, and never says nothing was written (`../../../core/library/versions/port/write-refusals.md`). Exit codes: 0 released or a dry run, 1 every refusal (`Unfinished` too), 3 not confirmed; no new code (`../../output-and-exit-codes/README.md`).

## The review and the records
- A file is named `template.toml` or by its fragment path, relative to `local/fragments/` (as `added`). The record's `template` or `fragment` field keeps a fragment named `template.toml` apart; the CLI never builds a library path, the layout being the adapter's.
- `FileMode::of` (`porcelain/release.rs`) decides `executable`, `plain` or `cleared` once, for the record and for the human `(EXECUTABLE)` and `(EXECUTABLE BIT REMOVED)`: a mark that changes alone leaves the content's diff empty.
- The question, `Release <name>@<version>? [y/N/d=show diff]`, is `release/question.rs`: its answers mean what an apply's do, but apply's question is bound to a project file's `ReviewedFile` and says "Apply?", so the release has its own.

## What it reads
- The library's committed content only: an edit that is not committed is neither reviewed nor released, and an uncommitted `template.toml` of the template is refused by the store, after the question.
- A name the library cannot use is known only to the store: a dry run shows the review, and the refusal comes after the `y`.
- A stdout that is not open at all (descriptor 1 closed, unlike a closed pipe) is taken by Rust's standard output as a sink: nothing is shown, and the question is still asked. `apply` does the same (`crate::output`).

Tests: `tests/e2e/tests/cli_template_release.rs` (the acceptance, the dry run and `--yes`, `d`, the records), `cli_template_release_refusals.rs` (each refusal: exit 1, one `error:` line, the library byte for byte), `cli_template_release_streams.rs` (argument bytes, stdin, a closed pipe, `NO_COLOR`); `crates/cli/src/porcelain/release/tests.rs` (`cleared`).
