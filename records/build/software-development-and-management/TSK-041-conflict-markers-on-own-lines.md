---
id: TSK-041
title: Every conflict marker ctxm writes stands on its own line
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-041-conflict-markers-on-own-lines
depends_on: [TSK-038, TSK-039]
scope: [crates/core/src/merge/**, crates/core/src/handler.rs, crates/core/src/markdown/update.rs, crates/core/src/toml/mod.rs, crates/core/src/byte_order_mark.rs, crates/core/src/resolve/markers.rs and crates/core/src/resolve/markers/tests.rs (only if detection can be simplified), tests/vectors/**, wiki/pages/core/formats/**, wiki/pages/core/history/plans/update-plan.md, wiki/pages/core/history/resolve.md]
wiki:
  - wiki/pages/development/golden-vectors.md   # writing vectors; od -c for byte cases
  - wiki/pages/core/formats/text-and-whole-file.md   # the plain-text merge (at the word limit: trim before adding)
  - wiki/pages/core/formats/toml.md   # the TOML merge (at the word limit)
  - wiki/pages/core/formats/markdown/update.md   # the Markdown per-section merge and its line fallback
  - wiki/pages/testing/probe-matrices.md   # matrix probing (at the word limit)
  - wiki/pages/testing/probes/bom-probes.md   # BOM cases around markers
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-039 reviewer]
approved_by: adam koc (standing approval for corrections)
---
## Must read
`[worker, reviewer, tester]`
- wiki/pages/core/formats/conflict-markers.md   # the glued-marker defect, with diffy's exact output
- wiki/pages/core/formats/handler-pitfalls.md   # closest model: edge shapes (CRLF, BOM) a vector matrix must cover
- wiki/pages/core/history/resolve.md   # how `resolve` detects markers; it must keep seeing them

`[worker]`
- wiki/pages/core/history/plans/update-plan.md   # where a handler `merge` conflict reaches the update

`[tester]`
- wiki/pages/testing/golden-vectors.md   # how vectors are run and written

## Goal
From the TSK-039 review (verbatim): "Only `<<<<<<< ours` is always a whole line. `diffy` 0.4.2 appends `|||||||
original`, `=======` and `>>>>>>> theirs` straight after the previous side's text. When a side's last line has no
final newline, the marker ends up on the same line as that text." `diffy::merge("a\nc", "a\nb", "a\nd")` gives
`"a\n<<<<<<< ours\nb||||||| original\nc=======\nd>>>>>>> theirs\n"`. The outcome wanted: a conflict ctxm writes
always has each marker on its own line and the user's text unchanged around it, for every handler.

## Acceptance criteria
```gherkin
Scenario Outline: markers stand on their own lines
  Given a 3-way merge that conflicts at the end of a file whose sides have no final newline (<format>)
  When the file is merged
  Then every marker line is a whole line, each side's text is unchanged byte for byte, and `ctxm resolve` sees the
    markers until the user removes them
  Examples:
    | format     |
    | Markdown   |
    | TOML       |
    | plain text |
```

## Constraints
- Correction: no other merge behaviour changes; every existing vector passes unchanged; new vectors per format.

## Out of scope
- Other conflict styles.

## Testing notes
The no-final-newline matrix (ours, base, theirs with and without) for each handler's `merge`.

## Release notes
(internal) Conflict markers always stand on their own lines.

## Log
- 2026-10-12: created by the Leader from proposed `conflict-markers-glued-without-final-newline` (TSK-039 reviewer).
  Milestone 3, wave 7.
- 2026-10-12: librarian batch 8800f28 set `wiki:` and Must read. Dispatched to worker (worktree), wave 7.
- 2026-10-12: submission ddaa013 on task/TSK-041-conflict-markers-on-own-lines (sentinel line ends on a conflict
  only; lenient detection in `resolve` kept). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/conflict-markers.md — diffy appends `||||||| original`, `=======`, `>>>>>>> theirs` straight after a side's text; `diffy::merge("a\nc","a\nb","a\nd")` output (now pinned in a unit test)
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — edge shapes CRLF, BOM, no final line break; an overriding `merge` is wrapped in `byte_order_mark::merge_unmarked` (CRLF and BOM rows in the matrix)
  Wiki: must-read wiki/pages/core/history/resolve.md — `find_marker` matches `<<<<<<< ours` whole-line and the trailing markers as line endings, never `=======`; the matrix asserts it still finds the markers
  Wiki: must-read wiki/pages/core/history/plans/update-plan.md — a handler `merge` conflict reaches the update as diff3 markers from `diffy` via update/merge.rs
  Wiki: read wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/formats/toml.md, wiki/pages/core/formats/markdown/update.md, tests/vectors/README.md
  Wiki: updated wiki/pages/core/formats/conflict-markers.md (the defect replaced by the sentinel fix, its CRLF trade-off, where the matrix and vectors live), wiki/pages/core/history/resolve.md, wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/formats/toml.md, wiki/pages/core/formats/markdown/update.md
  Wiki: saved ~15 min (conflict-markers.md — exact diffy output and the list of handlers to cover)
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: PASS (non-blocking: the break added before a marker is LF in CRLF files (documented
  trade-off); comment-only edit of resolve/markers.rs — Leader: accepted; a lenient side check in the matrix).
  Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/conflict-markers.md — diffy glues `||||||| original`, `=======`, `>>>>>>> theirs` to a side without a final newline (`"a\n<<<<<<< ours\nb||||||| original\nc=======\nd>>>>>>> theirs\n"`); used to verify the pinned test and the vectors
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — edge shapes CRLF, BOM, no final line break must be covered; new lines use the file's ending (source of finding 1)
  Wiki: must-read wiki/pages/core/history/resolve.md — `find_marker` matches `<<<<<<< ours` whole-line and the trailing markers as line endings, never `=======`; the matrix asserts detection still works
  Wiki: read .claude/rules/clean-code.md, wiki/pages/core/formats/text-and-whole-file.md, toml.md, markdown/update.md (diffs)
  Wiki: saved ~10 min (conflict-markers.md — exact diffy output made checking the fix and the pinned test quick)
