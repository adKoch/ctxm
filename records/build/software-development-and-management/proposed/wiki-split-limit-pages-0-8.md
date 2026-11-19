---
id:
title: Split the wiki pages at the word limit and nest the full folders
status: proposed
requirement: REQ-004
release: <next>
milestone:
branch: task/TSK-nnn-wiki-split-limit-pages
depends_on: []
scope: [wiki/pages/**, wiki/archive.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: librarian (0.7 release review)
approved_by:
---
## Goal
No page is over 570 words and no folder is at 10 items, with every link, README and `wiki:` of unstarted tasks true.

## Acceptance criteria
- Given the pages web-ui/checks/browser-drivers-0-6.md, core/history/plans/unapply-restore.md, web-ui/screens/structure.md, cli/porcelain.md, core/history/ctxm-folder/lock.md, core/history/plans/update-whole.md and core/history/plans/apply-plan.md, when the task is done, then each is at most 570 words and no fact is trimmed (rule lines are identical before and after).
- Given the folders pages root, cli, server, development, core/library, core/history, core/history/plans, testing/probes, web-ui/checks and web-ui/screens, when the task is done, then each holds at most 9 items.
- Given the changed paths, when `scripts/check-wiki.sh` runs and the old paths are grepped in wiki/ and docs/, then both are clean.

## Constraints
Rule lines are moved, never changed. Finished tasks' `wiki:` stay as they are.

## Out of scope
New content; code.

## Testing notes
`git grep -h '\*\*Rule' <rev> -- wiki | sed 's/^ *//' | sort` at base and head give the same output.

## Release notes
Wiki housekeeping only.

## Log
- 2026-11-19: proposed by the librarian in the 0.7 release review (investigation task, for the owner to approve for the next release).
