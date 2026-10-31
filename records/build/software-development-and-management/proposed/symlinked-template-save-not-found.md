---
id:
title: "Library: saving the description of a symlinked template.toml is refused as unknown, not a server error"
status: done in TSK-076
requirement: REQ-003
release: 0.3
milestone:
branch:
depends_on: [TSK-070]
scope: [crates/library-git/src/write/committed.rs, crates/library-git/src/tests/describe.rs, wiki/pages/core/library/editing-descriptions.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-070 reviewer
approved_by:
---
## Goal
A template whose committed `template.toml` is a symlink is not listed (storage-and-pins.md), and
editing-descriptions.md says a save for a name with no regular `template.toml` is `UnknownTemplate`
(`404 template-not-found`). Today such a save fails as `Failed(... is a symlink ...)`, which is `500 write-failed`.
Nothing is written either way; the refusal should match the page and the listing.

## Acceptance criteria
```gherkin
Scenario: a symlinked template.toml is an unknown template
  Given a library whose committed local/templates/ln/template.toml is a symlink
  When I save a description for ln
  Then nothing is written and the refusal is UnknownTemplate (404 template-not-found)
```

## Constraints
- Behaviour unchanged otherwise.

## Out of scope
- Following symlinks.
