---
id: TSK-050
title: TOML merge keeps a mixed file's line endings
status: submitted
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-050-toml-mixed-line-endings
depends_on: [TSK-048]
scope: [crates/core/src/toml/line_ending.rs, crates/core/src/toml/tests/**, tests/vectors/toml/**, wiki/pages/core/formats/toml.md, wiki/pages/core/formats/conflict-markers.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-048 worker]
approved_by: adam koc (standing approval for corrections)
---
## Goal
A TOML file with mixed line endings keeps each unrelated line's own ending through a combine or an update, and the
lines and conflict markers ctxm writes take the file's style (the style of its first line break), as every other
handler does (ADR-006).

Today `crates/core/src/toml/line_ending.rs` rewrites every line break as `\r\n` when the file holds a `\r\n`
anywhere, so in a file whose first break is `\n` every `\n` line becomes `\r\n` (an unrelated line changes its
ending), and per-key conflict markers end in `\r\n` while the line-based merge's end in `\n`
(`merge/mod.rs`, TSK-048).

## Acceptance criteria
```gherkin
Scenario: a mixed TOML file keeps its lines' endings
  Given a TOML file whose first line break is LF and a later one CRLF
  When a fragment is combined or an update merges a key
  Then every line ctxm did not change keeps its own line ending, and inserted lines and markers end in LF
```

## Out of scope
- Files with one line-ending style (already right).

## Testing notes
Combine and update a mixed TOML file (LF first, CRLF later, and the reverse) with and without a conflict; compare
bytes.

## Release notes
TOML files with mixed line endings keep each line's own ending.

## Log
- 2026-10-13: created by the Leader from proposed `toml-mixed-line-endings-rewritten` (TSK-048 worker); correction
  under the standing approval (it brings TOML to ADR-006's rule the other handlers follow). Milestone 5, wave 2, in
  parallel with TSK-021 and TSK-049 (no code overlap).
