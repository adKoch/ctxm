---
id:
title: "Core: a description is written the same way at compose and at save"
status: done in TSK-076
requirement: REQ-003
release: 0.3
milestone:
branch:
depends_on: [TSK-069, TSK-070]
scope: [crates/core/src/library/copy/template_text.rs, crates/core/src/library/manifest/description.rs, crates/core/src/library/tests/copy_modes.rs, crates/core/src/library/tests/format/description.rs, wiki/pages/core/library/editing-descriptions.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-070 worker
approved_by:
---
## Goal
A template's description goes into `template.toml` written the same way whether it was given at compose (TSK-069,
`copy/template_text.rs` through `toml_edit`) or saved later (TSK-070, `Manifest::replace_description`). Today compose
keeps invisible characters such as U+202E raw in the file, while a save escapes them. Both read back exactly, but a
reader of the file sees hidden characters in one case and not in the other.

## Acceptance criteria
```gherkin
Scenario: the same text is stored the same way
  Given a description with invisible characters, control characters, quotes and several lines
  When it is stored at compose and, for another template, saved later
  Then both template.toml files hold it in the same escaped form, and both read back exactly
```

## Constraints
- Behaviour unchanged otherwise: the text read back is the text given.

## Out of scope
- The API and the screens.
