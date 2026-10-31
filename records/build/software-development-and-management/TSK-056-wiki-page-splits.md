---
id: TSK-056
title: "Wiki: split pages near the 600-word limit"
status: completed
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
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-10-31: submission 27e59a2 (12 new pages, ctxm-folder.md split into a folder, 14 pages under 560 words, rule
  lines identical; build, lint, test, check-wiki pass). Worker's lines:
  Wiki: must-read wiki/guidelines.md — a longer page becomes a folder of the same name, and moving a rule without changing what it requires is fine (used for ctxm-folder/)
  Wiki: must-read wiki/pages/development/wiki-pages.md — after a move, run grep for the old name, because the check script never reads names (used to find every ctxm-folder.md link)
  Wiki: read wiki/archive.md, wiki/pages/README.md and the READMEs of every touched folder
  Wiki: updated wiki/archive.md (ctxm-folder.md split)
  Wiki: saved ~5 min (wiki/guidelines.md: the page-to-folder rule settled how to split inside a full folder)
  Wiki: cost ~5 min (the source of the "diffy full-line alignment" and "doc-comment convention" gaps: found in the TSK-050 and TSK-052 Logs and agents/librarian/usage-and-matching.md, not in any wiki page)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on 27e59a2. Non-blocking: (1) core/rendering/README.md:27 says "the literals
  above", which moved to sandbox.md; (2) browser-drivers.md `covers: [web/**]` while it describes agents/tester/
  scripts; (3) long lines were long before. Reviewer's lines:
  Wiki: must-read wiki/guidelines.md — a page over the limit becomes a folder of the same name, and a folder holds at most 10 items with its README; I used this to check the split of ctxm-folder.md into ctxm-folder/ and the folder counts
  Wiki: must-read wiki/pages/development/wiki-pages.md — the reviewer changes no page, and a rule is added, changed or removed only with the owner's approval; I used this for the before/after rule-line diff
  Wiki: read wiki/archive.md, wiki/pages/README.md, the READMEs of the touched folders, records/build/software-development-and-management/proposed/wiki-page-splits.md
  Wiki: saved ~5 min (wiki/guidelines.md: the folder and split limits settled the structure checks at once)
  Wiki: cost ~5 min (how to find stale links: no page says that most links in the wiki are paths in backticks, which a `[..](..)` link check misses)
  Reviewer note written for the librarian: agents/reviewer/wiki-split-review.md
- 2026-10-31: merge onto main 101f928 conflicts in wiki/pages/web-ui/README.md (TSK-055 edited it). Sent back to the
  worker to bring main into the branch, keep both sides' meaning, and stay within the wiki limits; then the reviewer
  checks the merge.
- 2026-10-31: resubmission a8ae1d6 (main merged in; README items-table conflict kept both rows; review notes 1 and
  2 taken; checks pass). Worker's lines:
  Wiki: must-read wiki/guidelines.md — a folder holds at most 10 items, README.md included (checked web-ui/ after the merge: 9)
  Wiki: must-read wiki/pages/development/wiki-pages.md — when text moves, grep for the old wording, because the check script never reads names (that is how the stale "literals above" pointer would be found)
  Wiki: updated wiki/pages/web-ui/README.md, wiki/pages/core/rendering/README.md, wiki/pages/web-ui/browser-drivers.md
  Wiki: saved ~0 min | cost ~0 min
- 2026-10-31: dispatched to reviewer, review round 2 (the merge).
- 2026-10-31: review round 2 PASS on a8ae1d6 (the merge), no findings. Reviewer's lines:
  Wiki: must-read wiki/guidelines.md — a folder holds at most 10 items, README.md included; I used this to check web-ui/ after the merge (9)
  Wiki: must-read wiki/pages/development/wiki-pages.md — a rule is changed only with the owner's approval, and the reviewer changes no page; I used this for the rule-line diff against main
  Wiki: read wiki/pages/web-ui/README.md, wiki/pages/web-ui/look.md, wiki/pages/core/rendering/README.md
  Wiki: saved ~0 min | cost ~0 min
- 2026-10-31: merged into main.
