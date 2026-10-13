---
id: TSK-048
title: Conflict markers take the file's line ending
status: completed
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-048-markers-follow-line-endings
depends_on: []
scope: [crates/core/src/merge/**, crates/core/src/markdown/update.rs, crates/core/src/markdown/tests/** (added after review round 1), crates/core/src/toml/conflict.rs, crates/core/src/toml/tests/**, crates/core/src/resolve/markers.rs, crates/core/src/resolve/markers/tests.rs, crates/core/src/update/tests/**, tests/vectors/**, tests/e2e/tests/** (expected marker bytes only), wiki/pages/core/formats/**, wiki/pages/core/history/**]
wiki:
  - wiki/pages/core/formats/text-and-whole-file.md   # text and whole-file handlers: their merge and marker use
  - wiki/pages/core/formats/toml.md   # TOML handler writes its own conflict markers (toml/conflict.rs)
  - wiki/pages/core/formats/markdown/merge-and-replace.md   # Markdown section merge conflicts
  - wiki/pages/core/history/plans/update-plan.md   # where conflicted results are planned and recorded
  - wiki/pages/core/history/plans/README.md   # plan identifiers stay deterministic
  - wiki/pages/testing/probe-matrices.md   # CRLF, LF, mixed, no-break matrices for review
  - wiki/pages/testing/probes/section-merge-probes.md   # conflict probes on Markdown sections
rounds: { review: 2/3, defect: 0/3 }
found_by: [milestone 4 test (tester)]
approved_by: adam koc, 2026-10-13 ("agree with your recommendations on 1-4")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/conflict-markers.md   # the marker shape and the `\n` line break the task changes; closest model
- wiki/pages/core/formats/handler-pitfalls.md   # line endings and BOM rules every handler follows

[worker, reviewer]
- wiki/pages/core/history/resolve.md   # resolve must still find LF and CRLF markers
- wiki/pages/development/golden-vectors.md   # vectors change only where CRLF markers change; list each

## Goal
In a file whose line-ending style is CRLF, the conflict markers ctxm writes end in CRLF too, so a conflicted file
opened in any editor has one line-ending style and every line break ctxm inserts follows the file's own style
(ADR-006: inserted text takes the file's line ending; owner decision 2026-10-13 after the milestone 4 test).

## Acceptance criteria
```gherkin
Scenario: markers in a CRLF file end in CRLF
  Given a CRLF file whose update conflicts, for every handler (text, Markdown, TOML, whole-file where it marks)
  When the update is planned
  Then every marker line, and any line break ctxm inserts next to a marker, ends in CRLF, and each side's text is
    otherwise byte for byte its own

Scenario: LF files are unchanged
  Given an LF file, or a file with no line break, whose update conflicts
  When the update is planned
  Then the result is byte for byte what ctxm writes today

Scenario: resolve still finds every marker
  Given conflicted files marked with CRLF markers, and files marked by earlier versions (LF markers in a CRLF file)
  When `ctxm resolve` runs on them without removing the markers
  Then each is refused naming the marker line
```

## Constraints
- The file's style is the core's existing rule (the style of its first line break, `\n` without one).
- Golden vectors per format in `tests/vectors/`; existing vectors change only where a CRLF file's markers change, and
  the Submission lists each changed vector.
- Markers stay whole lines (TSK-041); the plan identifiers stay deterministic.

## Out of scope
- The web UI (it already handles both marker shapes; TSK-049 adds a test case for CRLF markers).

## Testing notes
Plan updates on CRLF, LF, mixed and no-break files for every handler, with sides with and without a final line break;
compare bytes; run `ctxm resolve` on each shape.

## Release notes
Conflict markers in Windows-style (CRLF) files now use CRLF line endings.

## Log
- 2026-10-13: created by the Leader from the owner's decision on the milestone 4 test observation (core writes LF
  marker lines in CRLF files). Milestone 5 (after-test corrections), wave 1, in parallel with TSK-049 and TSK-021.
- 2026-10-13: librarian batch e1f9a03 set `wiki:` and Must read. Dispatched to worker (worktree), milestone 5 wave 1.
- 2026-10-13: submission 8530393 on task/TSK-048-markers-follow-line-endings (markers and inserted breaks take ours'
  first-break style via a two-tag scheme around `diffy`; LF output unchanged; one existing vector changed:
  text/update-crlf-conflict-without-final-break-puts-markers-on-own-lines; four new vectors; Markdown takes the style
  per section; TOML already writes CRLF when ours holds any CRLF → proposed). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/conflict-markers.md — the sentinel that ends a side without a final break, and the `\n`-only inserted break this task changes.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — a handler that writes new lines uses the file's ending, taken from its first line break (`line_ending.rs`).
  Wiki: must-read wiki/pages/core/history/resolve.md — `find_marker` ignores a `\r\n` ending and matches trailing markers at the end of a line, so CRLF and earlier LF markers are both found; no change needed.
  Wiki: must-read wiki/pages/development/golden-vectors.md — vectors are `-text` in .gitattributes and compared byte for byte, so CRLF expected files need no extra step; used `od -c` to check them.
  Wiki: also used wiki/pages/core/formats/toml.md (the per-key conflict block)
  Wiki: updated wiki/pages/core/formats/conflict-markers.md (markers and the inserted break take the file's style; the two-tag scheme; TOML and Markdown notes; matrix and vector pointers), wiki/pages/core/history/resolve.md (CRLF markers and earlier LF markers)
  Wiki: saved ~10 min (conflict-markers.md: the sentinel design and the matrix test to extend)
  Proposed: records/build/software-development-and-management/proposed/toml-mixed-line-endings-rewritten.md
- 2026-10-13: dispatched to reviewer, review round 1.
- 2026-10-13: review round 1: CHANGES REQUESTED (blocking: the Markdown handler merges per section, so the style comes
  from ours' section — a last CRLF section without a final break gets `\n` markers, and a mixed file can too; the wiki
  page says every handler follows the file's style; non-blocking: long lines in conflict-markers.md). Leader: scope
  widened to crates/core/src/markdown/update.rs and its tests (no concurrent task touches them). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/conflict-markers.md — the old sentinel scheme put a `\n` before markers; the review check that existing vectors are only added to (`git diff --name-status … | grep -v ^A`) shows the one allowed change.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — a handler that writes new lines uses the file's ending (its first line break), which is the rule the Markdown section case breaks.
  Wiki: must-read wiki/pages/core/history/resolve.md — `find_marker` ignores a `\r\n` ending and matches trailing markers, so CRLF markers and earlier LF markers are both found.
  Wiki: must-read wiki/pages/development/golden-vectors.md — case files are compared byte for byte, so CRLF expected files were checked with `od -c`.
  Wiki: also used wiki/pages/core/formats/markdown/merge-and-replace.md topic (section-by-section merge, read in code: markdown/update.rs)
  Wiki: missing — no page warns that per-section `merge_lines` calls see only the section, so file-level properties (line ending) must be passed in; noted in /home/adam/projects/context-manager/agents/reviewer/markdown-section-merge-line-ending-probe.md
  Wiki: saved ~10 min (conflict-markers.md: the matrix test and the vector check command)
- 2026-10-13: back to the worker, review round 2/3.
- 2026-10-13: round 2 submission 63874bd (Markdown passes the whole file's style to every section merge through
  `merge::merge_lines_in`; new vector markdown/update-crlf-heading-only-section-markers-take-crlf; no existing vector
  changed this round). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/conflict-markers.md — what the page said about the section-level style was untrue; corrected so it says what the code does.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — the file's style is its first line break, applied here to the whole Markdown file rather than to a section.
  Wiki: must-read wiki/pages/core/history/resolve.md — `find_marker` ignores `\r\n`; no change needed this round.
  Wiki: must-read wiki/pages/development/golden-vectors.md — CRLF case files need no extra step (`-text`); the new vector is compared byte for byte.
  Wiki: updated wiki/pages/core/formats/conflict-markers.md (style from the whole file, `merge_lines_in` for Markdown sections, the TOML mixed-file exception, the probing hint for a section that loses its only break, lines within 120 characters)
  Wiki: saved ~5 min (agents/reviewer/markdown-section-merge-line-ending-probe.md was absent from my worktree; the reproduction in the finding was enough)
  Proposed: records/build/software-development-and-management/proposed/toml-mixed-line-endings-rewritten.md (filed in round 1, unchanged)
- 2026-10-13: dispatched to reviewer, review round 2.
- 2026-10-13: review round 2: PASS. Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/conflict-markers.md — the check that existing vectors are only added to (`git diff --name-status main...<ref> -- tests/vectors | grep -v ^A`); it shows only the one listed vector.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — the file's style is its first line break; checked that it is now applied to the whole Markdown file, not to a section.
  Wiki: must-read wiki/pages/core/history/resolve.md — `find_marker` ignores `\r\n`, so the CRLF markers from this round are still found (matrix asserts `find_marker`).
  Wiki: must-read wiki/pages/development/golden-vectors.md — case files compared byte for byte; new CRLF vector checked with `od -c`.
  Wiki: read wiki/pages/core/formats/conflict-markers.md (round-2 edits)
  Wiki: saved ~5 min (conflict-markers.md: vector-diff check command)
  Proposed: records/build/software-development-and-management/proposed/toml-mixed-line-endings-rewritten.md (filed by the worker in round 1, unchanged; I reviewed it and it is well-formed)
- 2026-10-13: merged into main (9792855); scripts/check.sh ok.
