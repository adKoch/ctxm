---
id: TSK-nnn
title: A Markdown fragment's own BOM is not copied into the middle of the file
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-024]
scope: [crates/core/src/markdown/**, tests/vectors/markdown/**, wiki/pages/core/formats/markdown/**]
wiki: [wiki/pages/core/formats/markdown/merge-and-replace.md, wiki/pages/core/formats/handler-pitfalls.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-024 reviewer]
approved_by:
---
## Must read

## Goal
`markdown-merge` and `markdown-replace` keep a fragment's leading BOM (U+FEFF) as part of the first block they
insert, so it lands in the middle of the file. A BOM that is not at the start of a file is a zero-width character in
the text, and the line it starts is no longer a heading (`"\u{feff}## A"` is a paragraph to the next parse). Probed
on `main` @ d9001ad and on TSK-024's branch @ 6b7ae15, same result:
- `"# T\n"` + `"\u{feff}## A\ny\n"` gives `"# T\n\n\u{feff}## A\ny\n"`.
- `"## A\nx\n"` + `"\u{feff}intro\n\n## A\ny\n"` gives `"## A\nx\n\ny\n\n\u{feff}intro\n"` (preamble).
- A fragment that is only a BOM (`"\u{feff}"` or `"\u{feff}\r\n"`) counts as a preamble: `"# T\n"` gives
  `"# T\n\n\u{feff}\n"`, a change for a fragment with no content.
- With TSK-024, a BOM-only file `"\u{feff}"` + `"\u{feff}## A\ny\n"` gives `"\u{feff}\u{feff}## A\ny\n"`.

A fragment matched by heading loses the BOM correctly (`"\u{feff}## A\r\nx\r\n"` + `"\u{feff}## A\ny\n"` is fine),
because the outline skips it there. Fragments written on Windows editors often start with a BOM.

Wanted outcome: the fragment's BOM is never written into the file; the file's own BOM (if any) stays first, and an
empty file keeps the fragment's bytes as they are.

## Acceptance criteria
```gherkin
Scenario: a fragment's BOM does not reach the middle of the file
  Given an existing file "# T\n" and the fragment "\u{feff}## A\ny\n"
  When they are combined with markdown-merge
  Then the result is "# T\n\n## A\ny\n"
```
