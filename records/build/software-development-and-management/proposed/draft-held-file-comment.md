---
id:
title: "Correction: comments and pages still say a draft holds a left-out file"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-171]
scope: [crates/core/src/unapply/remaining.rs, wiki/pages/core/history/ctxm-folder/draft-preview.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-171 worker
approved_by:
---
## Goal
Since TSK-171 a draft that drops a template releases its files as `unapply --template` does; no file is held. The
doc comment of `finish_taken_out` (`unapply/remaining.rs`) still says "a file held with its original (a draft's; …)",
and `draft-preview.md` lists what a `PreviewFile` holds without its new `managed` field. Readers are told the old
behaviour (both files were outside TSK-171's scope).

## Acceptance criteria
```gherkin
Scenario: the words match the behaviour
  When the comment of finish_taken_out and draft-preview.md are read
  Then neither says a draft holds a file, and draft-preview.md names PreviewFile::managed
```

## Out of scope
- Any change in behaviour.
