---
id:
title: "Web stub: the comment of author-checks.ts says the stub repeats the merge-type checks, but not the target-support one"
status: done in TSK-103
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: []
scope: [web/stub/author-checks.ts]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - librarian (0.4 maintenance batch after milestone 2)
approved_by:
---
## Goal
The head comment of `web/stub/author-checks.ts` says it refuses "in its order" what the server refuses and lists
"merge types" among the entry checks the stub repeats. Since TSK-101 the server also refuses a merge type its
target's format cannot use (`append` on `CLAUDE.md`); the stub does not (TSK-102, which would have copied the rule,
was canceled). The comment must say that this check is not repeated, as it already does for the written-path checks.

## Acceptance criteria
```gherkin
Scenario: the comment names what the stub does not repeat
  When the head comment of web/stub/author-checks.ts is read
  Then it says a merge type unsupported by the target's format is not refused by the stub
```
## Constraints
- Comment only; behaviour unchanged.
## Out of scope
- Making the stub refuse it (TSK-102 was canceled).
## Testing notes
- `scripts/check.sh`.
## Release notes
- None (internal).
## Log
