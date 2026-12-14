---
covers: [crates/cli/src/commands/library.rs, crates/cli/src/commands/templates.rs, crates/cli/src/porcelain/versions.rs, crates/core/src/library/error.rs, crates/core/src/library/error/**, tests/e2e/tests/cli_library_status*.rs, tests/e2e/tests/cli_show_presets.rs]
reviewed: 2026-12-14
---
# `ctxm library status` and the version list

The command that prints what the library says about its versions, and the version list `ctxm show <template>` ends with
(REQ-010 §2.5, f, A1.2, Q4; behaviour `check-library-versions`).

- **Rule (REQ-010 D4, owner on Q-O18, "List and go on"):** `library status` exits 0 whenever it read the library,
  whatever it lists; a template it cannot read is listed as `unreadable` and the status goes on. Exit 1, one `error:`
  line, only for a library or store that cannot be read.

## The flow (`commands/library.rs`, `status`)
1. `open_library`, then the core's `library_warnings` (`../../core/library/versions/status.md`): the warnings of every
   template, in name order, each template's release state first, then its links to older versions.
2. Human: each warning's `Display`, the core's sentence (`coding@2.1-b` form); `no warnings` when there are none.
   `--porcelain`: one `library-warning` record each (`porcelain/versions.rs`), nothing for none.
3. Exit 0. The command writes nothing.

The four words are the core's (`LibraryWarning::name`, `words/warning.rs`); `docs/cli.md` lists them with their
sentences and
the record's fields.

## The version list and format-2 target preview (`commands/templates.rs`, `show`)
`ctxm show` accepts `-p`/`--preset` (comma-separated or repeated; later wins), quoted `<template>(p1,p2)[@<version>]`
shorthand (refusing combining both, parsed by `TemplateWithPresets` in `commands/named.rs`), and `--var NAME=VALUE`.
Because `TemplateWithPresets` treats any `(` or `)` in `<template>` as preset shorthand, legacy template names
containing parens remain readable via `ctxm templates` / `ctxm apply` rather than `ctxm show`, while legacy names with
`,` alone remain readable in `ctxm show`.
It resolves presets through `PresetScope::of_manifest` at the template's `ReadFrom` (`Now` or `Release`) and previews
format-2 targets with `Flattened::preview_targets` (`../../core/library/templates/target-rendering.md`) without
`project` built-ins. A target with an unfilled variable prints `<raw> (unrendered)` in human output and keeps the raw
expression in the existing porcelain `entry` target field (`porcelain::preview_flattened`).

After the preview, `Releases::of_template` (the template's name read whole) gives the releases the latest first:
`versions, latest first:` and a line `  <version> (commit <c>)` each, or the word `unreleased`. `--porcelain` adds a
`version` record per release after the `variable` records, none for a template never released. The order is the core's
(`../../core/library/versions/README.md`); no adapter or command sorts.

## The records' last fields
An `unversioned` record ends with how the template differs from its latest version, `ChangeSinceLatest`'s word
(`words/warning.rs`): `edited`, or `newer-links` when only its links without a version would be released at newer
versions; the
human sentence says the same. An `unreadable` record's last field is the core's error message with its names as they are
(`LibraryError::raw_message`; it can span lines), escaped once by the record as every field, so a script that unescapes
the field once gets the plain reason. The human line names the template once, then what is wrong inside it
(`LibraryError::problem_inside` with `Names::OneLine`): names escaped as in any line, the message's own lines escaped
whole (`\n` for a line break, `\\` for a backslash, so a written `\n` stays apart), the core's own words as written; the
record's field still names the template. Both are built from the same sentences (`library/error/sentences.rs`), so they
cannot say different things.

Tests: `tests/e2e/tests/cli_library_status.rs`, and `cli_library_status_escaping.rs` (the `unreadable` field escaped
once).
