---
covers: [crates/core/src/library/manifest/description.rs, crates/core/src/library/writer.rs, crates/library-git/src/write/description.rs, crates/library-git/src/write/committed.rs]
reviewed: 2026-11-01
---
# Editing a template's description

Built in TSK-070 (REQ-003 §2.3): the UI's Edit / Save of a template's Markdown description. One save is one library
commit, as composing is.

## The text (core, no IO)
`Manifest::replace_description(template, text, description)` returns the new `template.toml` text:
- An existing `description` value is replaced where it stands (its span from `toml_edit::ImDocument`). Every other
  byte stays the same: comments, key order, quoting, line endings.
- No description, but a `[template]` header: a `description = ...` line goes right after the header line.
- No `[template]` at all: a `[template]` table is appended at the end, where a table can always start.
- A `[template]` written inline or with dotted keys and no description is refused (`Unreadable`, "give
  `[template]` a header line"). An existing description inside one is still replaced in place.
- Inserted line breaks follow the file: CRLF if the file has any, else LF.
- The value is a TOML basic string. Multi-line text becomes `"""` plus a newline (which TOML drops), with the text's
  line breaks raw. `\`, `\r`, controls and invisible characters (the core's hidden set, `paths::is_hidden`) become
  escapes. A `"` is escaped where another quote follows or the text ends, so no run of
  three closes the string. Any text reads back exactly; no hidden character lands in the file raw.
- The result is parsed again and must equal the old manifest with the new description; otherwise it is refused.
- The string is `Manifest::description_string(description)`. Compose (TSK-069, `copy/template_text.rs`) writes its
  description with it too, as the raw value of a `toml_edit` item, so a description given at compose and one saved
  later look the same in the file (TSK-076).

## The commit (`LibraryWriter::store_description`)
`store_description(template, read_at, description)` on `GitLibrary` (`write/description.rs`):
- The checked-out branch's tip must be `read_at`, the full commit id the page read. Otherwise `WriteError::Stale`
  (API `409 library-changed`). A detached `HEAD` is `DetachedHead`.
- Only an existing local template is changed: a name that is not canonical, or has no regular
  `local/templates/<name>/template.toml` in the tip, is `UnknownTemplate` (`404 template-not-found`). A committed
  symlink as that file or as the template's folder counts as none, as in the listing
  (`write/committed.rs`, TSK-076). Subscriptions do not exist yet, so no read-only refusal is needed until they
  come (ADR-005).
- The working-tree file and the index entry must still be the committed version: same bytes and mode, a regular file
  reached through no symlink. Otherwise `Unsaved(path)` (`409 unsaved-changes`) and the user's change stays.
  The check is `holds_committed` (`write/committed.rs`), shared with the authored-template save, which also
  compares the execute bit on disk; the description save does not.
- An invalid `template.toml` or a refused splice is `Template(LibraryError)` (mapped like `library` errors).
- The same description again writes nothing and returns the tip.
- Order, as for a copy (`writing-copies.md`): checks, blob and tree (the tip's tree with only that file
  changed, mode kept), working-tree file, index, commit with message `Change the description of template <name>`.
  A failed commit puts the file and the index entry back. A bare repository gets the commit only.
- `write.rs` shares `fresh_index`, `NewCommit` and `commit` with the copy.

Tests: `crates/core/src/library/tests/format/description.rs` (hostile text, placement),
`crates/library-git/src/tests/describe.rs`, e2e `tests/e2e/tests/library_description.rs` (also runs the CLI's
library commands on a multi-line description). The CLI shows no descriptions; the server lists them
(`description` label).
