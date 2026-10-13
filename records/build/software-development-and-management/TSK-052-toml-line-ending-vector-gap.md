---
id: TSK-052
title: TOML mixed line endings — LF-first clean update vector
status: completed
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-052-toml-line-ending-vector-gap
depends_on: [TSK-050]
scope: [tests/vectors/toml/update-lf-first-mixed-file-*/**, crates/core/src/toml/tests/line_endings.rs]
wiki:
  - wiki/pages/development/golden-vectors.md   # vector folder layout and file names
  - wiki/pages/testing/golden-vectors.md   # when vectors are required
  - wiki/pages/testing/probe-matrices.md   # line-ending matrix the new case completes
  - wiki/pages/development/working-in-worktrees.md   # branch and worktree handling
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-050 reviewer]
approved_by: standing approval (correction)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/toml.md   # TSK-050 mixed line-ending rule the vector pins (LF-first, changed lines end in LF)
- wiki/pages/core/formats/handler-pitfalls.md   # line endings and BOM cases
- wiki/pages/development/golden-vectors.md   # how to lay out the new vector

## Goal
The TOML mixed-line-ending matrix of TSK-050 is complete: an LF-first file updated without a conflict has a
golden vector, and the line-ending tests follow the codebase's doc-comment convention.

## Acceptance criteria
```gherkin
Scenario: LF-first mixed file, clean update
  Given a TOML file whose first line break is LF and that also has CRLF lines
  And an update that changes keys on lines of both styles without a conflict
  When the golden vectors run
  Then the result keeps every untouched line's own ending and the changed lines end in LF

Scenario: doc comments sit above attributes
  Given crates/core/src/toml/tests/line_endings.rs
  When it is read
  Then every test's doc comment sits above its #[test] attribute
```

## Constraints
- Behaviour unchanged: no change to production code. Existing vectors are only added to.

## Out of scope
- Other formats' line-ending vectors.

## Testing notes
- The new vector passes with the current code; the TSK-050 reviewer's probe found
  `"x = 0\ny = 1\r\nz = 1\n"`-shaped inputs give `Clean("x = 2\ny = 1\r\nz = 3\n")`.

## Release notes
- None (test coverage only).

## Log
- 2026-10-13: written by the Leader from the TSK-050 review's non-blocking items 1 and 2 (verbatim in TSK-050's
  Log). Correction with standing approval.
- 2026-10-13: librarian batch 4a3dba8 set `wiki:` and Must read (no flags). Dispatched to worker (worktree), milestone 5 wave 2.
- 2026-10-13: submission 32008e6 (vector update-lf-first-mixed-file-changed-lines-take-lf; doc comment moved above
  `#[test]`; production code unchanged). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — in a mixed file a kept line keeps its own ending, and a line the merge writes (new or changed key) takes the style of the first break
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — toml_edit writes every ending as \n and the handler restores them itself (crates/core/src/toml/line_ending.rs)
  Wiki: must-read wiki/pages/development/golden-vectors.md — case files are operation/base/ours/theirs plus exactly one expected, compared byte for byte; tests/vectors/** is -text, so CRLF cases need no extra step
  Wiki: read wiki/pages/testing/probe-matrices.md (line-ending matrix)
  Wiki: saved ~5 min (development/golden-vectors.md)
- 2026-10-13: dispatched to reviewer, review round 1.
- 2026-10-13: review round 1 PASS on 32008e6. Notes (non-blocking): check-notices failed on the branch only because
  its base predates TSK-051; theirs dropping `# kept` matches the toml.md comment rule. Reviewer note
  agents/reviewer/stale-base-check-failure.md for the librarian. Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/toml.md — in a mixed file a kept line keeps its own ending, and a line the merge writes (new or changed key, marker) takes the style of the first break
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — toml_edit writes `\n` and line_ending.rs restores the file's endings, so the vector exercises that restore path
  Wiki: must-read wiki/pages/development/golden-vectors.md — a case is operation/base/ours/theirs plus one expected, compared byte for byte, and tests/vectors/** is -text
  Wiki: also used wiki/pages/core/formats/toml.md (comment-only changes in the new render are dropped; explains theirs dropping `# kept`)
  Wiki: saved ~5 min (core/formats/toml.md)
- 2026-10-13: merged into main.
