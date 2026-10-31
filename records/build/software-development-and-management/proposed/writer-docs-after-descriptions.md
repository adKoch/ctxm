---
id:
title: "Docs: the write port and the git writer's probes still describe store_copy only"
status: done in TSK-076
requirement: REQ-003
release: 0.3
milestone:
branch:
depends_on: [TSK-070]
scope: [wiki/pages/architecture/ports-and-adapters.md, wiki/pages/testing/git-writer-probes.md, crates/library-git/src/library.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-070 worker
approved_by:
---
## Goal
Since TSK-070, `LibraryWriter` has a second method, `store_description`, and `GitLibrary` has a second way to
write its working tree and index (`crates/library-git/src/write/description.rs`). Three texts outside TSK-070's scope
still describe one write only:
- `wiki/pages/architecture/ports-and-adapters.md` (about line 39) names `store_copy(&CopyPlan)` as the write port.
- `wiki/pages/testing/git-writer-probes.md` covers `write.rs` probes only; it lists none for a description save
  (stale `read_at`, a user's change in the working tree or the index, a symlinked `template.toml`).
- The doc comment of `GitLibrary` in `crates/library-git/src/library.rs` says "Only `store_copy` touches them"
  (the working tree and the index).
A reader of any of them misses that a description save also writes the library. The behaviour is in
`wiki/pages/core/library/editing-descriptions.md`.

## Acceptance criteria
```gherkin
Scenario: the write port and the git writer are described with both writes
  Given the port page, the git writer probe page and GitLibrary's doc comment
  When a reader looks up what writes the library
  Then each names store_copy and store_description, or points at editing-descriptions.md
```

## Out of scope
- Any change of behaviour.
