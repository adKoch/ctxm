---
id: TSK-050
title: TOML merge keeps a mixed file's line endings
status: working
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-050-toml-mixed-line-endings
depends_on: [TSK-048]
scope: [crates/core/src/toml/line_ending.rs, crates/core/src/toml/tests/**, tests/vectors/toml/**, wiki/pages/core/formats/toml.md, wiki/pages/core/formats/conflict-markers.md]
wiki:
  - wiki/pages/development/golden-vectors.md   # new byte-exact mixed-ending vectors (LF first, CRLF first, with conflict)
  - wiki/pages/testing/probe-matrices.md   # line-ending matrix (mixed, both orders) for reviewer and tester
  - wiki/pages/core/history/plans/update-plan.md   # how the update merge reaches the handler (per-key, then line fallback)
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-048 worker]
approved_by: adam koc (standing approval for corrections)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/conflict-markers.md   # TSK-048: markers take the file's ending; its TOML per-key exception is what this task removes
- wiki/pages/core/formats/toml.md   # the handler design: CRLF restore on output, per-key conflict block

[worker]
- wiki/pages/core/formats/handler-pitfalls.md   # toml_edit writes LF; the line-ending rules every handler follows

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
- 2026-10-13: librarian batch dd59dff set `wiki:` and Must read (flag: toml.md over the word limit, trim before editing). Dispatched to worker (worktree), milestone 5 wave 2.
