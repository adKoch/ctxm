---
covers: [crates/cli/src/commands/library.rs, crates/cli/src/commands/templates.rs, crates/cli/src/porcelain/versions.rs, tests/e2e/tests/cli_library_status.rs]
reviewed: 2026-11-27
---
# `ctxm library status` and the version list

The command that prints what the library says about its versions, and the version list `ctxm show <template>` ends with (REQ-010 §2.5, f, A1.2, Q4; behaviour `check-library-versions`).

- **Rule (REQ-010 D4, owner on Q-O18, "List and go on"):** `library status` exits 0 whenever it read the library, whatever it lists; a template it cannot read is listed as `unreadable` and the status goes on. Exit 1, one `error:` line, only for a library or store that cannot be read.

## The flow (`commands/library.rs`, `status`)
1. `open_library`, then the core's `library_warnings` (`../../core/library/versions/status.md`): the warnings of every template, in name order, each template's release state first, then its links to older versions.
2. Human: each warning's `Display`, the core's sentence (`coding@2.1-b` form); `no warnings` when there are none. `--porcelain`: one `library-warning` record each (`porcelain/versions.rs`), nothing for none.
3. Exit 0. The command writes nothing.

The four words are the core's (`LibraryWarning::name`, `words.rs`); `docs/cli.md` lists them with their sentences and the record's fields.

## The version list (`commands/templates.rs`, `show`)
After the preview, `Releases::of_template` (the template's name read whole) gives the releases the latest first: `versions, latest first:` and a line `  <version> (commit <c>)` each, or the word `unreleased`. `--porcelain` adds a `version` record per release after the `variable` records, none for a template never released. The order is the core's (`../../core/library/versions/README.md`); no adapter or command sorts.

## What the records do not carry
`ChangeSinceLatest` (edited, or only newer links) has no fixed word in the core, so `unversioned` has no field for it; the human sentence says it. An `unreadable` record's last field is the core's error text, which can span lines: the record escapes it as every field.

Tests: `tests/e2e/tests/cli_library_status.rs`.
