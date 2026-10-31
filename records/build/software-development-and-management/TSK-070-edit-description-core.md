---
id: TSK-070
title: "Core + library: a template's description can be changed, as one commit"
status: submitted
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-070-edit-description-core
depends_on: []
scope: [crates/core/src/library/manifest.rs, crates/core/src/library/writer.rs, crates/core/src/library/tests/format.rs, crates/core/src/library/tests/memory_store.rs, crates/library-git/src/write.rs, crates/library-git/src/write/**, crates/library-git/src/tests.rs, crates/library-git/src/tests/describe.rs, tests/e2e/tests/library_description.rs, wiki/pages/core/library/**]
wiki:
  - wiki/pages/core/library/joining.md   # TSK-069 stores a description at compose with the same writer
  - wiki/pages/core/library/templates.md   # template.toml fields
  - wiki/pages/architecture/ports-and-adapters.md   # the LibraryWriter port
  - wiki/pages/testing/probe-matrices.md   # hostile text cases
  - wiki/pages/testing/e2e.md   # e2e test layout
  - wiki/pages/cli/library-and-config.md   # ctxm templates, which reads descriptions
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/writing-copies.md   # closest model: one commit in the git library, refusals, index handling
- wiki/pages/core/library/template-toml.md   # template.toml format: the description and the bytes to keep
- wiki/pages/core/library/storage-and-pins.md   # subscribed libraries are read-only (ADR-005)

[reviewer, tester]
- wiki/pages/testing/git-writer-probes.md   # probes of the git writer

## Goal
A local template's description can be replaced with Markdown text of several lines and stored as one library
commit, refused when the library changed since it was read, so the UI can offer Edit / Save (REQ-003 §2.3).

## Acceptance criteria
```gherkin
Scenario: a description is saved as one commit
  Given a local template t and the library at commit C
  When I save a new description of several lines for t, read at C
  Then the library has one new commit that changes only t's description, and reading t gives the new text exactly

Scenario: a stale save is refused
  Given the library moved on since commit C
  When I save a description read at C
  Then nothing is written and the refusal says the library changed

Scenario: subscribed templates are not changed
  Given a template from a subscribed library
  When I save a description for it
  Then nothing is written and the refusal says it is read-only

Scenario: other content is kept
  Given t's template.toml with comments, entries, links and variables
  When its description changes
  Then everything else in the file is byte for byte the same

Scenario: the CLI reads multi-line descriptions
  Given a library whose descriptions span several lines
  When I run ctxm templates and the other library commands
  Then they work, and scripts/check.sh passes
```

## Constraints
- The core does no IO (ADR-002); the write goes through the library writer (ADR-005: subscribed content is changed
  only by copying). Hostile text (control characters, TOML quotes, hidden characters) is stored and read back
  exactly or refused with a reason.

## Out of scope
- Composing (TSK-069 stores a description at compose). The HTTP API and the screens (TSK-072, TSK-074).

## Testing notes
- Core unit tests; the git library tests against a temporary library; one e2e test that saves and reads back.

## Release notes
- A template's description can be changed.

## Log
- 2026-10-31: written by the Leader from REQ-003 and the v0.3 plan (approved by the owner, 2026-10-31: "approved").
  Librarian references before dispatch.
- 2026-10-31: scope set so it does not overlap TSK-069 (wave 1): no new core module (`library/mod.rs` is TSK-069's);
  this task owns the library-git test registry `src/tests.rs`.
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-10-31: dispatched to worker (worktree), milestone 2 wave 1.
