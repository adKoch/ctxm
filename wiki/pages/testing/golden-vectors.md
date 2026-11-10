---
covers: [tests/vectors/**]
reviewed: 2026-11-10
---
# Golden vectors

A golden vector pins the behaviour of a merge or a format handler: given an input (target file, fragment, merge type),
the expected result is a stored file. A change in output shows up as a diff of files.

## When required
- **Rule (ADR-001):** golden vectors accompany every merge and format handler change.
- **Rule (ADR-006):** every handler change comes with golden vectors in `tests/vectors/<format>/`.

## What they should cover
Per ADR-006 handlers preserve formatting and comments, so vectors should show what stays untouched as well as what
changes. Examples of the approved behaviour: Markdown append into a matching heading instead of duplicating it; TOML
adds missing keys and keeps comments; plain text `append-unique` skipping duplicate lines; whole file only replaces
or skips. Conflict marking in 3-way merges (ADR-004) also needs vectors.

Edge shapes worth a vector for any handler (list in `../core/formats/pitfalls/edge-shapes.md`): CRLF, a BOM, fragment
front matter, a fragment subsection before its parent, a former replace-marker line (plain text since ADR-011),
dotted TOML keys, and a conflict that no single unit shows. Markdown shapes already handled: setext, trailing `#`s,
headings in quotes, HTML comments and indented code, duplicate headings, no final newline.

Binary files and CRLF files are covered by vectors too: case files are compared as bytes, so "a binary file is never
overwritten without a merge type" and "line endings stay as they were" are proved by data (`whole-file/binary-*`,
`text/append-crlf-keeps-line-endings`).

The runner has no path override:
a case outside the vector folder needs a unit test in a copy of the crate (TSK-125 review).
Layout and runner: `../development/golden-vectors/README.md`. They run in the minimal tier (`scripts/test.sh`).
