---
id: TSK-059
title: "Web UI: project screens and merge view in the new look"
status: completed
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-059-project-screens
depends_on: [TSK-057]
scope: [web/src/views/ProjectsScreen.svelte, web/src/views/ProjectScreen.svelte, web/src/views/LocalDiffScreen.svelte, web/src/views/IncomingScreen.svelte, web/src/views/ConflictScreen.svelte, web/src/lib/*.svelte, web/src/lib/inserted-lines.ts, web/tests/projects.test.ts, web/tests/resolve*.test.ts, web/tests/project*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and how the merge view is tested
  - wiki/pages/web-ui/editor/line-endings.md   # CRLF behaviour the resolution must keep
  - wiki/pages/web-ui/checks/browser-check.md   # the 0.1 browser check to rerun; dark mode in Chrome
  - wiki/pages/web-ui/screens/operations.md   # the project calls kept unchanged
  - wiki/pages/server/api-contract.md   # project call details
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/editor/merge-view.md   # the editor, undo and markers whose behaviour must not change
- wiki/pages/web-ui/screens/structure.md   # project-side screens and conventions
- wiki/pages/web-ui/screens/look.md   # StatusBadge, tones, diff and CodeMirror colours in both themes; the contrast test
- wiki/pages/web-ui/contract.md   # the resolve flow and CSP nonce for CodeMirror

- New wiki content goes in: wiki/pages/web-ui/screens/screens-0-2.md, section "Projects" (shared with TSK-058, which writes "Library"; whoever merges second keeps both sections).

## Goal
The project side (projects, project status, local diff, incoming changes, the merge view) uses the look of TSK-055
inside the frame of TSK-057, with file states as coloured badges and conflicts easy to spot (REQ-002 §2.2).

## Acceptance criteria
```gherkin
Scenario: projects as cards
  Given projects that are clean, conflicted and missing
  When I open Projects
  Then each project shows as a card with its path and a summary of its state

Scenario: file states as badges
  Given a project with conflicted, modified, unchanged, missing and unreadable files
  When I open it
  Then each file's state shows as its badge, conflicted files come first, and resolving one is a clear action

Scenario: diffs read well in both themes
  Given a local diff and incoming changes
  When I view them in light and in dark
  Then added and removed lines are clearly told apart in both

Scenario: the merge view keeps its behaviour
  Given a conflicted file with CRLF lines, hostile content and a refusal from the server
  When I resolve it, use undo, and review the resolution
  Then it behaves as in 0.1 (line endings, undo, plan-changed, markers-left) in the new look

Scenario: hostile names and content
  Given the stub's project with hostile names and content
  When it shows on these screens
  Then names and content are escaped and marked as in 0.1
```

## Constraints
- REQ-002 §3. Behaviour of 0.1 unchanged: same API calls, same writes. CodeMirror's styles keep using the CSP nonce.
- Correction (librarian, 2026-10-31): the comment at web/src/lib/inserted-lines.ts line 5 names the old wiki path
  `wiki/pages/web-ui/browser-check.md`; it is now `wiki/pages/web-ui/checks/browser-check.md`. No other change to that file.

## Out of scope
- The library side (TSK-058); the filter (TSK-060).

## Testing notes
- Vitest on the stub; the Vite dev server in light and dark and at 400 px; the 0.1 browser check.

## Release notes
- The project screens and the merge view in the new look.

## Log
- 2026-10-31: written by the Leader from the approved v0.2 plan. Wave 3, in parallel with TSK-058.
- 2026-10-31: librarian recheck and web-ui restructure 7bd658a updated `wiki:` and Must read. Librarian's line:
  Proposed: change that comment [web/src/lib/inserted-lines.ts line 5, naming wiki/pages/web-ui/browser-check.md, now checks/browser-check.md] to the new path. Any worker may fix it as a correction.
  Leader: added to this task's scope and Constraints (only TSK-059 works in web/src/lib/ in wave 3).
- 2026-10-31: dispatched to worker (worktree), milestone 1 wave 3.
- 2026-10-31: submission bd22555 (project screens in PageHeader/Cards/StatusBadges; Projects calls getProjectStatus
  per present project for the card summary; tables become blocks under 40rem; DiffLines bars; ErrorBox, CodeMarks,
  DiffLines on tokens; inserted-lines.ts comment path; checks pass; Chrome 1200/400 px light/dark). Leader on the
  API question: "same API calls" means the same read-only operations and the same writes as 0.1; calling the
  existing status GET for each present project is within it. Worker's lines:
  Wiki: must-read wiki/pages/web-ui/editor/merge-view.md — undo/history and kept line endings live in MergeEditor/line-endings.ts, so I left both untouched and only restyled around them; "Long paths" needed its heading rule moved because the h2 is now PageHeader's
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — "a component sets no literal colour" and writes ask first (resolveConflict only after confirmation): kept; ErrorBox/CodeMarks/DiffLines moved off literal colours
  Wiki: must-read wiki/pages/web-ui/screens/look.md — StatusBadge's word is always the text, STATE_TONES gives each state its own tone; used for file badges and the per-project summary badges
  Wiki: must-read wiki/pages/web-ui/contract.md — CodeMirror keeps the CSP nonce, no Svelte transitions or inline styles; nonce test in resolve.test.ts still passes, only stylesheet CSS added
  Wiki: read wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/screens/shell.md, wiki/pages/web-ui/screens/operations.md, wiki/guidelines.md
  Wiki: created wiki/pages/web-ui/screens/screens-0-2.md (section "Projects": cards, badges, diff bars, 400 px layout, gotchas)
  Wiki: updated wiki/pages/web-ui/screens/README.md, wiki/pages/web-ui/editor/merge-view.md
  Wiki: saved ~10 min (look.md — the dark-mode `Emulation.setEmulatedMedia` recipe and the `#app` override gotcha)
  Wiki: cost ~10 min (why a screenshot did not show a change: the Vite dev server ignored edits made with `sed -i`; now a gotcha in screens-0-2.md)
  Proposed: records/build/software-development-and-management/proposed/redundant-component-colours.md
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on bd22555. Non-blocking: (1) ProjectsScreen puts ErrorBox (a div) inside a `<p
  class="summary">`, invalid HTML; (2) the long-title rule repeats in four project screens and the narrow-table CSS
  in two (fix would be in lib/ui/PageHeader.svelte, outside scope); (3) praise for the minimal, tested status calls;
  (4) praise: merge view untouched. Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/editor/merge-view.md — undo/history and kept line endings live in MergeEditor and line-endings.ts; I checked that neither is in the diff, and that "Long paths" now names PageHeader's h2 rule.
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — "a component sets no literal colour": I checked that ErrorBox, CodeMarks, DiffLines and the new screen styles use only tokens.
  Wiki: must-read wiki/pages/web-ui/screens/look.md — StatusBadge always shows the state's word and STATE_TONES gives each state its own tone; the new test checks five distinct tone classes.
  Wiki: must-read wiki/pages/web-ui/contract.md — CodeMirror keeps the CSP nonce, with no inline styles or transitions; only component stylesheets were added and the dist CSP check passes.
  Wiki: read wiki/pages/web-ui/screens/operations.md, wiki/pages/web-ui/screens/screens-0-2.md (new), .claude/rules/clean-code.md
  Wiki: missing — nothing says a block-level component (ErrorBox, Card) must not go inside a `<p>`; I noted it in /home/adam/projects/context-manager/agents/reviewer/svelte-component-in-paragraph.md
  Wiki: saved ~5 min (structure.md, the no-literal-colour rule gave a direct check)
- 2026-10-31: merge onto main cbf5a55 conflicts in wiki/pages/web-ui/screens/README.md and screens-0-2.md (TSK-058's
  "Library" section). Sent back to the worker to bring main in, keep both sections (split by side if over the
  limit, as the screens README says), then the reviewer checks the merge.
- 2026-10-31: resubmission 2cff2a1 (main e3dd105 merged in; shared page split into screens-0-2.md and
  screens-0-2-projects.md, siblings rather than a folder; review suggestion 1 taken). The repeated project-side
  wrapping rule the worker points out is already in TSK-062 (views/*.svelte). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/editor/merge-view.md — confirmed in round 1; only its link changed
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — confirmed in round 1
  Wiki: must-read wiki/pages/web-ui/screens/look.md — confirmed in round 1
  Wiki: must-read wiki/pages/web-ui/contract.md — confirmed in round 1
  Wiki: read wiki/guidelines.md (600-word page limit, at most 10 items per folder), the screens README (split by side past 500 words)
  Wiki: created wiki/pages/web-ui/screens/screens-0-2-projects.md (project side of the split)
  Wiki: updated wiki/pages/web-ui/screens/screens-0-2.md (pointer to the project page), wiki/pages/web-ui/screens/README.md, wiki/pages/web-ui/editor/merge-view.md
  Wiki: saved ~5 min (screens/README.md — the "split it by side" instruction settled how to resolve the conflict)
- 2026-10-31: dispatched to reviewer, review round 2 (the merge).
- 2026-10-31: review round 2 PASS on 2cff2a1. Non-blocking: (3) sibling pages instead of a screens-0-2/ folder →
  librarian maintenance; (4) one long line in screens-0-2-projects.md:22; (5) screens-0-2.md `covers:` overlaps the
  project views → librarian; (6) name wrapping now only in TSK-062 (TSK-061 narrowed). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/editor/merge-view.md — only its "Long paths" link changed, now to `../screens/screens-0-2-projects.md`, which exists.
  Wiki: must-read wiki/pages/web-ui/screens/structure.md — confirmed in round 1; the merge adds no literal colour.
  Wiki: must-read wiki/pages/web-ui/screens/look.md — confirmed in round 1; badges unchanged by the merge.
  Wiki: must-read wiki/pages/web-ui/contract.md — confirmed in round 1; no CSS or nonce change in the merge beyond one margin.
  Wiki: read wiki/guidelines.md (600-word limit, a longer page becomes a folder, at most 10 items per folder), wiki/pages/web-ui/screens/README.md
  Wiki: saved ~3 min (guidelines.md limits gave a direct check of the split)
- 2026-10-31: merged into main.
