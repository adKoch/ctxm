---
id: TSK-056
title: "Wiki: split pages near the 600-word limit"
status: working
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-056-wiki-page-splits
depends_on: []
scope: [wiki/**]
wiki:
  - wiki/pages/development/wiki-pages.md   # page form and gap rules
  - wiki/archive.md   # list of removed pages
  - wiki/pages/README.md   # index to keep true
rounds: { review: 0/3, defect: 0/3 }
found_by: [v0.1 release review (librarian)]
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved")
---
## Must read
[worker, reviewer]
- wiki/guidelines.md   # split, folder and rule-line rules
- wiki/pages/development/wiki-pages.md   # how pages are written

## Goal
Every wiki page the 0.1 release review found near the 600-word limit is under it with room to grow, so the next task
that edits one does not have to split it first. Rules are only moved or reworded, never changed.

## Acceptance criteria
```gherkin
Scenario: pages under the limit
  Given the wiki after the change
  When the words of each page listed in proposed/wiki-page-splits.md, and of wiki/pages/web-ui/browser-check.md, are counted
  Then none has more than 560 words

Scenario: the structure holds
  Given the wiki after the change
  When scripts/check-wiki.sh runs
  Then it passes, and no link, README line or task's wiki: reference points to a page that moved

Scenario: rules unchanged
  Given every rule line before the change
  When the wiki after the change is read
  Then each rule line is still there, with the same meaning
```

## Constraints
- Folders at 10 items get a subfolder or a merge, as `wiki/guidelines.md` says.
- `wiki/pages/web-ui/**` is shared text with TSK-054 and TSK-055 in the same wave; keep their meaning when merging.
- Task items not yet started (TSK-057..060) whose `wiki:` names a moved page: their `wiki:` is updated by the
  librarian's references batch, not by this task.

## Out of scope
- Rule changes, source code, records.

## Testing notes
- `scripts/check-wiki.sh`; `wc -w` on the listed pages; lines over 120 characters on touched pages.

## Release notes
- None (wiki upkeep).

## Log
- 2026-10-31: written by the Leader from proposed/wiki-page-splits.md (v0.1 release review). Wave 1.
- 2026-10-31: librarian batch 99ed939 set `wiki:` and Must read. Dispatched to worker (worktree), milestone 1 wave 1.
- 2026-10-31: Leader on the librarian's flag: wiki/pages/web-ui/browser-check.md (588 words) added to scenario 1,
  since the UI tasks edit web-ui/** next.
