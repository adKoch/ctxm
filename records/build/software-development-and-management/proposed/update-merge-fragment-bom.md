---
id: TSK-nnn
title: A fragment's byte-order mark does not break a 3-way update
status: proposed
requirement: REQ-001
release: <with the update flow>
milestone: <n>
branch:
depends_on: [TSK-026]
scope: [crates/core/src/markdown/**, crates/core/src/text/**, tests/vectors/markdown/**, tests/vectors/text/**, wiki/pages/core/formats/**]
wiki: [wiki/pages/core/formats/markdown/update.md, wiki/pages/core/formats/markdown/merge-and-replace.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-026 reviewer]
approved_by:
---
## Must read

## Goal
TSK-026 strips a fragment's leading BOM in `combine` (ADR-014 decision 6), but `FormatHandler::merge` (the 3-way
update, `markdown/update.rs`, `merge/mod.rs`) gets base and theirs with the BOM still in them. Probed on 375c699:
`MarkdownHandler.merge("\u{feff}## A\nx\n", "# T\n\n## A\nx\n", "\u{feff}## A\ny\n")` is `Conflicted`, with the
BOM written into the middle of the conflict text; the same shapes without the BOM merge cleanly to
`"# T\n\n## A\ny\n"`. Since `combine` now writes the fragment without its BOM, a stored base or new fragment that
keeps it no longer matches the file. No product code calls `merge` yet, so this matters once the update flow is
built. The outcome wanted: a fragment's BOM never causes a conflict or reaches the middle of the file in an update.

## Acceptance criteria
```gherkin
Scenario: a fragment's BOM does not conflict in an update
  Given a base and a new fragment starting with a BOM, and the file the base was merged into
  When the file is updated
  Then the result is the same as for the fragments without a BOM
```
