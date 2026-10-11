---
id: TSK-038
title: A fragment's byte-order mark never causes a conflict in a 3-way update merge
status: completed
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
rounds: { review: 1/3, defect: 0/3 }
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
- 2026-10-11: submission 0c23f52 on task/TSK-038-update-merge-fragment-bom (`merge_unmarked` wraps every handler's
  merge; BOM-only behaviour changes listed for the reviewer). Worker's lines:
  Wiki: must-read wiki/pages/core/formats/markdown/update.md — when all three have the same headings, the update merges section by section, otherwise line by line. The BOM is now removed before that choice is made, so the headings line up.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — `byte_order_mark.rs` is the shared helper; `append`/`prepend` strip the fragment's BOM and keep the file's first. I applied the same rule to `merge`.
  Wiki: must-read wiki/pages/development/golden-vectors.md — `three-way-merge*` operations take `base`/`ours`/`theirs` and `expected`, compared byte for byte.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — a fragment starting with a BOM must never reach the middle of the file; a merge must also cover CRLF and conflict shapes.
  Wiki: also used wiki/pages/testing/probes/bom-probes.md — strip the BOM on both sides of a comparison (here: from all three inputs).
  Wiki: updated wiki/pages/core/formats/markdown/update.md, wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/formats/toml.md, wiki/pages/core/formats/handler-pitfalls.md, wiki/pages/testing/probes/bom-probes.md
  Wiki: saved ~10 min (wiki/pages/development/golden-vectors.md)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: PASS (non-blocking: repeated Clean/Conflicted re-wrapping; the BOM matrix test lives in
  merge/tests.rs; TOML vectors not run against old code, covered by the matrix). Reviewer's lines:
  Wiki: must-read wiki/pages/testing/probes/bom-probes.md — strip the BOM on both sides of a comparison and include a conflicting shape; the matrix test does both (file × base × theirs, with clean and conflicting shapes).
  Wiki: must-read wiki/pages/core/formats/markdown/update.md — a section-by-section merge only when all three have the same headings, so a BOM on the first heading used to push the Markdown merge into the line merge; stripping it first fixes the probe case.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — `byte_order_mark.rs` is the shared BOM helper and the default `merge` is the line merge (`diffy`) for text and whole-file; the new wrapper sits there.
  Wiki: must-read wiki/pages/development/golden-vectors.md — `three-way-merge*` cases take `base`/`ours`/`theirs` plus exactly one `expected` or `expected-conflict`, compared byte for byte; the new vectors comply.
  Wiki: also used .claude/rules/clean-code.md (rules 10, 11, 17)
  Wiki: saved ~5 min (wiki/pages/testing/probes/bom-probes.md)
  Wiki: cost ~1 min (no python3 on the host to show vector bytes; noted in agents/reviewer/vector-bytes-inspection.md)
