---
id: TSK-048
title: Conflict markers take the file's line ending
status: submitted
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-048-markers-follow-line-endings
depends_on: []
scope: [crates/core/src/merge/**, crates/core/src/toml/conflict.rs, crates/core/src/toml/tests/**, crates/core/src/resolve/markers.rs, crates/core/src/resolve/markers/tests.rs, crates/core/src/update/tests/**, tests/vectors/**, tests/e2e/tests/** (expected marker bytes only), wiki/pages/core/formats/**, wiki/pages/core/history/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [milestone 4 test (tester)]
approved_by: adam koc, 2026-10-13 ("agree with your recommendations on 1-4")
---
## Must read
(set by the librarian)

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
