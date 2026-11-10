---
covers: [crates/core/src/json/**, tests/vectors/json/**]
reviewed: 2026-11-09
---
# JSON layout and parser

A JSON merge splices edits into the existing text, so the file keeps its key order, indentation and line endings
and new text is written in the file's style (ADR-020 §4).

## Where new text goes
- Everything the fragment does not touch stays byte for byte; a merge that adds nothing returns the file unchanged
  (`combine.rs` plans the edits, then applies them in one pass by offset).
- New members and array entries go after the container's last entry, in the fragment's order. In a container whose
  entries sit on their own lines, each new one gets a line at the indentation of the last entry; in a container
  written on one line they follow on that line with its separator (`,` or `, ` as between its first two entries).
- An empty container (`{}`, `[]`) spreads its new entries over lines when the file does (or, for a file that is
  only `{}`, when the fragment does); a file written on one line stays on one line.

## How new text is written (`layout.rs`)
- A new value the fragment wrote on one line keeps its text (`["a", "b"]` stays compact); one on several lines is
  rewritten in the file's style.
- The file's style: one indentation step (taken from the first container with entries on their own lines, else the
  fragment's, else two spaces) per level, and the file's spacing after `:` (else the fragment's, else `: `).
- Line endings: new lines take the file's first break (`line_ending.rs`), else the fragment's. In a mixed file the
  lines kept keep their own ending.

## Parser
JSON is parsed by a small strict parser of our own (`parse.rs`, `scalar.rs`): it records each value's byte range,
which no crate in the workspace does, so no dependency was added (ADR-012). It follows RFC 8259: no comments,
trailing commas or BOM. A key twice in one object makes the text invalid (ADR-020, Consequences), and so does
nesting deeper than 128 levels, which guards the stack. A lone `\u` surrogate is valid and compares as U+FFFD, so
two different lone surrogates are one string: as keys of one object they count as one key, and the text is invalid.
