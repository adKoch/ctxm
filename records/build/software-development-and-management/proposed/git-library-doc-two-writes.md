---
id:
title: "Docs: GitLibrary's doc comment still names two writes"
status: done in TSK-090
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: [TSK-082]
scope: [crates/library-git/src/library.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-082 reviewer
approved_by:
---
## Goal
The doc comment of `GitLibrary` (`crates/library-git/src/library.rs`, lines 17-18) says "Only the two writes touch
them" (the working tree and the index), naming `store_copy` and `store_description`. Since TSK-082,
`store_template` (`write/author.rs`) writes the working tree and the index too. A reader misses the third write.
The file was outside TSK-082's scope.

## Acceptance criteria
```gherkin
Scenario: the doc comment names every write
  When a reader opens GitLibrary's doc comment
  Then it names every LibraryWriter method that touches the working tree and the index
```

## Constraints
- Comment only; no change in behaviour.

## Out of scope
- Other docs.

## Testing notes
- Read the comment; `scripts/check.sh` passes.

## Release notes
- None (internal).
