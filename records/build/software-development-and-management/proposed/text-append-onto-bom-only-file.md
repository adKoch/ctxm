---
id: TSK-nnn
title: Text append onto a BOM-only file adds no blank first line
status: proposed
requirement: REQ-001
release: <n>
milestone: <n>
branch:
depends_on: [TSK-026]
scope: [crates/core/src/text/**, tests/vectors/text/**, wiki/pages/core/formats/text-and-whole-file.md]
wiki: [wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/formats/handler-pitfalls.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-026 reviewer]
approved_by:
---
## Must read

## Goal
A text file that holds only a BOM (`"\u{feff}"`) is treated as a line without a final break by `append` and
`append-unique`. Probed on f678360: appending `"b\n"` gives `"\u{feff}\nb\n"`, so the file gains an empty first line.
`prepend` (since TSK-026) and Markdown merge give `"\u{feff}b\n"`. This is old behaviour, also on base a8a3b56. The
outcome wanted: a BOM-only text file is empty in substance, as in Markdown (`markdown/merge-and-replace.md`).

## Acceptance criteria
```gherkin
Scenario: appending to a file that holds only a BOM
  Given the text file "\u{feff}" and the fragment "b\n"
  When they are combined with append or append-unique
  Then the result is "\u{feff}b\n"
```
