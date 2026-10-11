---
id: TSK-038
title: A fragment's byte-order mark never causes a conflict in a 3-way update merge
status: working
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-038-update-merge-fragment-bom
depends_on: [TSK-026]
scope: [crates/core/src/markdown/**, crates/core/src/merge/**, crates/core/src/toml/**, crates/core/src/text/**, crates/core/src/whole_file/**, crates/core/src/byte_order_mark.rs, crates/core/src/handler.rs, tests/vectors/**, wiki/pages/core/formats/**, wiki/pages/testing/probes/bom-probes.md]
wiki:
  - wiki/pages/core/formats/markdown/update.md   # the fragment BOM case from TSK-026 and how markdown updates merge
  - wiki/pages/core/formats/text-and-whole-file.md   # BOM rules per merge type, shared byte_order_mark.rs
  - wiki/pages/core/formats/handler-pitfalls.md   # 3-way merge edge cases of the handlers
  - wiki/pages/development/golden-vectors.md   # layout and harness of merge vectors
  - wiki/pages/testing/golden-vectors.md   # when vectors are required
  - wiki/pages/testing/probes/bom-probes.md   # BOM matrix of files and fragments
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-026 reviewer]
approved_by: adam koc (ADR-014 decision 6, "strip a fragment's BOM"; correction under standing approval)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/markdown/update.md   # closest model: the Markdown 3-way merge and its vectors
- wiki/pages/core/formats/text-and-whole-file.md   # BOM rules per merge type, shared byte_order_mark.rs
- wiki/pages/development/golden-vectors.md   # layout and harness for the new vectors

[worker]
- wiki/pages/core/formats/handler-pitfalls.md   # 3-way merge edge cases of the handlers

[reviewer, tester]
- wiki/pages/testing/probes/bom-probes.md   # BOM matrix of files and fragments

## Goal
TSK-026 strips a fragment's leading BOM in `combine` (ADR-014 decision 6), but `FormatHandler::merge` (the 3-way
update, `markdown/update.rs`, `merge/mod.rs`) gets base and theirs with the BOM still in them. Probed on 375c699:
`MarkdownHandler.merge("\u{feff}## A\nx\n", "# T\n\n## A\nx\n", "\u{feff}## A\ny\n")` is `Conflicted`, with the
BOM written into the middle of the conflict text; the same shapes without the BOM merge cleanly to
`"# T\n\n## A\ny\n"`. The outcome wanted: a fragment's BOM never causes a conflict or reaches the middle of the file
in an update, for every handler.

## Acceptance criteria
```gherkin
Scenario Outline: a fragment's BOM does not conflict in an update
  Given a base and a new fragment starting with a BOM, and the file the base was merged into (<format>)
  When the file is merged three ways
  Then the result is the same as for the fragments without a BOM, and the file's own BOM stays first if it had one
  Examples:
    | format     |
    | Markdown   |
    | TOML       |
    | plain text |
```

## Constraints
- Every existing vector passes unchanged; new vectors for each format's BOM case (golden-vector harness as it is).
- No other merge behaviour changes.

## Out of scope
- The update plan and the lock (TSK-015).

## Testing notes
The BOM matrix (file with and without a BOM × base and theirs with and without) for each handler's `merge`.

## Release notes
(internal) Updates ignore a fragment's byte-order mark.

## Log
- 2026-10-11: created by the Leader, split out of TSK-015 (librarian flag: 5 areas), from proposed
  `update-merge-fragment-bom` (TSK-026 reviewer). Milestone 3, wave 5, in parallel with TSK-015 and TSK-037.
  `wiki:` taken from TSK-015's references by the Leader; Must read set by the librarian below.
- 2026-10-11: librarian 70cb3f7 set references after the split. Dispatched to worker (worktree), wave 5.
