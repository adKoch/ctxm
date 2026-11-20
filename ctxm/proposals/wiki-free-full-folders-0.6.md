---
id:
title: "Wiki: free the full folders"
status: proposed
requirement: REQ-004
release: 0.6
milestone: 1
branch:
depends_on: []
scope: [wiki/pages/**, wiki/archive.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - 0.5 librarian release review
approved_by:
---
## Must read
- wiki/guidelines.md   # limits: at most 10 items per folder, README per folder
## Goal
These five folders hold 10 items, so the next page there would break the limit: wiki/pages (README plus 9 areas), development, cli, core/history, testing/probes. Nest related pages into subfolders (README as the overview), keep every README and link true, and update `wiki:` of tasks not yet started.
## Acceptance criteria
```gherkin
Scenario: folders have room
  Given the wiki after the task
  When `scripts/check-wiki.sh` runs and the items of each of the five folders are counted
  Then each holds 8 items or fewer and the check passes
Scenario: links stay true
  Given pages were moved
  When every backticked path and relative link in the wiki is checked
  Then none points at a moved path
```
## Constraints
Rule lines move unchanged; moves are not edits of rules. Finished tasks' `wiki:` paths are not edited.
## Out of scope
Changing page content beyond links and READMEs.
## Testing notes
`scripts/check-wiki.sh`; `ls | wc -l` per folder.
## Release notes
Wiki folders reorganised (no product change).
