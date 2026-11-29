---
covers: [crates/core/src/markdown/**, crates/core/src/json/edits.rs, tests/vectors/**]
reviewed: 2026-11-10
---
# Offset-based edit plans

A handler that plans edits (insert at, replace a range) breaks ADR-006's "change only what it must" in the ways
below (`handler-pitfalls.md` holds the other pitfalls).

A handler that plans edits (insert at, replace a range) against the untouched text and applies them in one pass, sorted
by start, must skip an edit that lands inside a replaced range, or the cursor moves back and text the replace removed
is written again. `markdown-replace` (ADR-011) needs the same guard. JSON's `edits.rs` reports the overlap instead
(`applied` gives `None`), and the update then merges lines (`../json/update/`).
- The Markdown plan composes each edit against the output before it (TSK-024): several edits at one offset leave one
  blank line between them, and a fragment preamble is always set apart by one blank line. Moving any decision from the
  untouched text to the output changes results for other multi-edit shapes: list joining stays decided on the untouched
  text. Diff base and branch over a file-by-fragment matrix (`../../../testing/method/probe-matrices.md`) and group the
  changed lines by file: a file that changes on one or two fragments is the unintended change.
