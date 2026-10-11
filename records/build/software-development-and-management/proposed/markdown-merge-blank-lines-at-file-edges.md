---
id: TSK-nnn
title: Markdown merge sets sections apart by one blank line at the file's edges
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch: task/TSK-nnn-markdown-blank-lines-at-edges
depends_on: [TSK-006]
scope: [crates/core/src/markdown/edits.rs, crates/core/src/markdown/section_merge.rs, crates/core/src/markdown/tests/**, tests/vectors/markdown/**]
wiki:
  - wiki/pages/core/formats/markdown.md
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-006 reviewer]
approved_by:
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/markdown.md   # inserted blocks are set apart by one blank line

## Goal
`markdown-merge` and `markdown-replace` set inserted text apart from what precedes it by exactly one blank line, also
when the file is empty or its last line has no line break. Found by probing `main` @ bdd0f8b (and TSK-006 6227ecb,
same result), fragment `## A\ny\n\n## B\nz\n`:
- existing `## A\nx` (no final break): `## A\nx\n\ny\n\n\n## B\nz\n` — two blank lines before `## B`.
- existing `# T` (one line, no break): `# T\n\n## A\ny\n\n\n## B\nz\n` — two blank lines before `## B`.
- existing empty file: `## A\ny\n## B\nz\n` — the blank line between the fragment's sections is lost, so the
  result differs from the fragment itself. Same with a preamble: `intro\n\n## A\ny\n` gives `intro\n## A\ny\n`.
- Same cause, another symptom (TSK-006 f4eba72): with a CRLF file ending in a lone `\r` (`## A\r\nx\r`), two
  blocks inserted at the end each complete the `\r` with `\n`, so the second one writes a bare `\n` line into the
  CRLF file: `…x\r\n\r\ny\r\n\n\r\n## B\r\nz\r\n`. Each edit at the same offset composes its leading break
  against the untouched text, not against the edit placed there before it.

It matters because the result is the user's file: stray or missing blank lines are unrequested changes (ADR-006) and
show up as noise in diffs and in the history.

## Acceptance criteria
```gherkin
Scenario Outline: an inserted section is set apart by one blank line
  Given an existing Markdown file <file>
  When the fragment "## A\ny\n\n## B\nz\n" is combined with markdown-merge
  Then exactly one blank line precedes "## B" in the result
  Examples:
    | file                         |
    | "## A\nx" (no final break)   |
    | "# T" (one line, no break)   |
    | "" (empty)                   |
```

## Constraints
- Golden vectors for each row; everything outside the edits stays byte-identical.

## Out of scope
- Line-ending style (TSK-006).

## Testing notes
`scripts/check.sh`; compare bytes.

## Release notes
Markdown merges no longer add or drop a blank line at the start or end of a file.
