---
id: TSK-024
title: Markdown merges set inserted text apart by exactly one blank line, also at the file's edges
status: working
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-024-markdown-blank-lines-at-edges
depends_on: [TSK-006, TSK-023]
scope: [crates/core/src/markdown/edits.rs, crates/core/src/markdown/section_merge.rs, crates/core/src/markdown/lines.rs, crates/core/src/markdown/tests/**, tests/vectors/markdown/**, wiki/pages/core/formats/markdown.md, wiki/pages/core/formats/markdown/** (if the page is split), wiki/pages/core/formats/README.md, wiki/pages/testing/probe-matrices.md (the "Known" blank-line line)]
wiki:
  - wiki/pages/testing/golden-vectors.md   # vectors are compared as bytes
  - wiki/pages/core/formats/text-and-whole-file.md   # the text handler's separator rules, for comparison
  - wiki/pages/development/rust-workspace.md   # clean-code rules for the edit planner
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-006 reviewer]
approved_by: adam koc (chat, 2026-10-11 — "yes, fix the blank lines"; proposed markdown-merge-blank-lines-at-file-edges)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/handler-pitfalls.md   # line endings and the offset-based edit plan TSK-006 fixed (closest model)
- wiki/pages/core/formats/markdown.md   # how sections and blank-line separators are inserted
- wiki/pages/development/golden-vectors.md   # byte-exact vectors, one per row

[reviewer, tester]
- wiki/pages/testing/probe-matrices.md   # the file-edge shapes (no final break, one line, empty, lone \r) to probe

## Goal
`markdown-merge` and `markdown-replace` set inserted text apart from what precedes it by exactly one blank line —
also when the file is empty, has one line, or its last line has no line break — so a merge adds no stray blank lines
and loses none of the fragment's own (ADR-006: change only what must change).

## Acceptance criteria
```gherkin
Scenario Outline: an inserted section is set apart by one blank line
  Given an existing Markdown file <file>
  When the fragment "## A\ny\n\n## B\nz\n" is combined with markdown-merge
  Then the result is <result>
  Examples:
    | file                       | result                              |
    | "## A\nx" (no final break) | "## A\nx\n\ny\n\n## B\nz\n"         |
    | "# T" (one line, no break) | "# T\n\n## A\ny\n\n## B\nz\n"       |
    | "" (empty)                 | "## A\ny\n\n## B\nz\n" (the fragment) |

Scenario: a preamble keeps its blank line in an empty file
  Given an empty existing file and the fragment "intro\n\n## A\ny\n"
  When they are combined with markdown-merge
  Then the result is the fragment, byte for byte

Scenario: several edits at one offset compose against each other
  Given a CRLF file ending in a lone "\r" ("## A\r\nx\r")
  When a fragment adds text to "## A" and a new section "## B"
  Then the result uses CRLF throughout, with exactly one blank line before "## B"

Scenario: markdown-replace follows the same spacing
  Given the same files as above
  When a fragment section replaces "## A" and adds "## B"
  Then exactly one blank line precedes "## B" and nothing outside the edits changes

Scenario: existing results stay as they are
  When the golden vectors that do not involve these edge shapes run
  Then their expected outputs are unchanged
```

## Constraints
- Golden vectors for every row and scenario; everything outside the edits byte-identical.
- If an existing vector's expected output changes, it must be one of the edge shapes above; list each in the
  Submission with the reason.
- `wiki/pages/core/formats/markdown.md` is at the 600-word limit: split it into a folder per `wiki/guidelines.md` if
  the change needs words there.

## Out of scope
- Line-ending style (TSK-006, done); TOML and plain text spacing.

## Testing notes
Compare bytes; the probe matrix in `wiki/pages/testing/probe-matrices.md` lists more shapes to try.

## Release notes
Markdown merges no longer add or drop a blank line at the start or end of a file.

## Log
- 2026-10-11: created by the Leader from proposed/markdown-merge-blank-lines-at-file-edges.md (owner: "yes, fix the
  blank lines"). Milestone 2; runs in parallel with TSK-022 (no shared files).
- 2026-10-11: librarian batch e5eede9/215562d set `wiki:` and Must read. Scope adds probe-matrices.md (remove its "Known" blank-line line). Dispatched to worker (worktree), in parallel with TSK-022.
- 2026-10-11: submission 30fe5a1 on task/TSK-024-markdown-blank-lines-at-edges. Worker's lines:
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — an offset-based edit plan must skip edits that start inside a replaced range, and the plan is the model for the apply loop (kept in `apply`)
  Wiki: must-read wiki/pages/core/formats/markdown.md — sections insert at the end of their parent's text, with one blank line between blocks (updated with the compose-against-output rule)
  Wiki: must-read wiki/pages/development/golden-vectors.md — a case is `operation` + `existing`/`fragment` + `expected`, compared byte for byte, so vectors with no final line break and an empty file work as written
  Wiki: must-read wiki/pages/testing/probe-matrices.md — the edge shapes (no final break, one line, empty, lone `\r`) to probe; replaced its "Known" blank-line item
  Wiki: updated wiki/pages/core/formats/markdown.md, wiki/pages/testing/probe-matrices.md
  Wiki: saved ~10 min (probe-matrices.md Known line pointed straight at the cause) | cost ~3 min (the 600-word limit)
- 2026-10-11: dispatched to reviewer, review round 1.
