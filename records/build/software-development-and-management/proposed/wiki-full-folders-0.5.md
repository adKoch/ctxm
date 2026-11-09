---
id:
title: "Wiki: free the full folders and split the pages over 560 words"
status: done by the librarian, 3e23980 (0.5 release-start batch)
requirement: REQ-004
release: 0.5
milestone: 1
branch: task/TSK-nnn-wiki-full-folders
depends_on: []
scope: [wiki/pages/web-ui/**, wiki/pages/testing/**, wiki/pages/development/packaging.md, wiki/pages/core/history/plans/unapply-plan.md, wiki/archive.md]
wiki:
  - wiki/guidelines.md   # limits and the finished-tasks rule
  - wiki/pages/development/wiki-pages.md   # how to move and split pages
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - librarian (0.4 release review)
approved_by:
---
## Must read
[librarian]
- wiki/guidelines.md   # page and folder limits
## Goal
web-ui/, web-ui/screens/, testing/ and testing/probes/ each hold 10 items, so a new page cannot be added without a merge; look.md, screens-0-2.md, cli-binary-probes.md, packaging.md, mutation-and-mode-probes.md, addresses.md and unapply-plan.md are at 570–592 words. Each folder has room for new pages and each page is under 560 words, with every README and link true and the `wiki:` of tasks not yet started updated.
## Acceptance criteria
```gherkin
Scenario: folders have room
  When the item count of web-ui, web-ui/screens, testing and testing/probes is taken
  Then each folder holds at most 8 items

Scenario: pages are short
  When the word count of the seven named pages is taken
  Then each is at most 560 words

Scenario: nothing is lost
  When the wiki check and a link check run
  Then both pass, and no fact of a moved or split page is missing from its successors
```
## Constraints
- Rules are moved, not changed. Facts are split into pages, not trimmed. Finished tasks' `wiki:` paths are not edited.
## Out of scope
- Code, tests, other pages.
## Testing notes
- `scripts/check-wiki.sh`; resolve every backticked `.md` path against its page's folder.
## Release notes
- None (internal).
## Log
- 2026-11-05: filed by the Leader from the librarian's 0.4 release review (investigation task, verbatim), for 0.5 planning.
- 2026-11-09: done by the librarian in the 0.5 release-start batch (no worker task needed): web-ui/ 8 items, web-ui/screens/ 8, testing/ 8, testing/probes/ 7; the seven pages split (largest now 471 words). Leader: close this item.
