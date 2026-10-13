---
id: TSK-049
title: "Merge view: undo, multi-line inserted text, long paths"
status: completed
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-049-merge-view-corrections
depends_on: []
scope: [web/**, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/structure.md   # where the merge view and conflict screen live
  - wiki/pages/core/formats/text-and-whole-file.md   # line-ending rule the content must keep
  - wiki/pages/development/web-toolchain.md   # adding an npm dependency (undo) and the lockfile
  - wiki/pages/server/api-contract.md   # planResolution and resolveConflict, the only write
  - wiki/pages/core/history/resolve.md   # what resolve refuses: markers left in content
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-020 reviewer, milestone 4 test (tester)]
approved_by: adam koc, 2026-10-13 ("agree with your recommendations on 1-4")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/README.md   # the screens, the Line endings rule of TSK-020, closest model
- wiki/pages/web-ui/browser-check.md   # the driver and the multi-line insertion reproduction
- wiki/pages/core/formats/conflict-markers.md   # marker shapes (LF now, CRLF after TSK-048) the view must handle

[worker, reviewer]
- wiki/pages/web-ui/testing.md   # stub and component tests

## Goal
Three corrections to the web UI's conflict screen found by the TSK-020 review and the milestone 4 test, approved by
the owner:
- **Undo:** the merge view's result editor has no undo history, so Ctrl+Z does not undo a mistaken edit or a chunk taken
  with the arrow (TSK-020 review round 3, suggestion 1; proposed `merge-view-undo`).
- **Multi-line inserted text:** text inserted through the browser's text insertion (`Input.insertText` over the
  DevTools protocol, the path an input method that commits text takes) gave an extra empty line after the first line
  in 15 of 30 runs, LF and CRLF files alike, and once reached the reviewed diff. Typing and pasting were clean (60 of
  60). It is not known whether a plain CodeMirror does the same (proposed `merge-view-multiline-insert`).
- **Long paths:** a long project path in the conflict screen's header gives the whole page a horizontal scrollbar
  (proposed `long-path-header-wrap`).

## Acceptance criteria
```gherkin
Scenario: an edit or a taken chunk can be undone
  Given a conflicted file open in the merge view
  When the user edits it or takes a chunk with the arrow, then undoes (and redoes)
  Then the result editor shows the text before (after) that change, and a resolution reviewed afterwards carries the
    file's own line endings for every untouched line

Scenario: multi-line inserted text adds exactly its lines
  Given a file open in the merge view, LF or CRLF
  When multi-line text is inserted through the browser's text insertion
  Then the result holds exactly that text in the file's line-ending style, with no extra line; if the cause lies
    outside ctxm's code, the Submission says so with the evidence

Scenario: CRLF conflict markers
  Given a CRLF file whose conflict markers end in CRLF (as the core will write them, TSK-048)
  When it is opened, the markers are removed and the resolution reviewed
  Then each marker shows on its own line and the content sent keeps CRLF throughout

Scenario: long paths stay within the page
  Given a project whose path is far longer than the screen is wide
  When its conflict screen opens
  Then the page has no horizontal scrollbar and the path is still shown as its `shown` text
```

## Constraints
- The UI is a client of the contract only; the only write stays `resolveConflict` after a reviewed `planResolution`.
- New npm dependencies (for example for undo) per ADR-012: the reviewer decides, impactful ones go to the owner.
- The line-ending rule of TSK-020 stays (wiki/pages/web-ui/README.md, Line endings).

## Out of scope
- The core's markers (TSK-048); other screens.

## Testing notes
Component tests against the stub; the multi-line insertion reproduced with the tester's driver
(`INSERT=native REPEAT=10 agents/tester/run-m4-browser.sh <scratch>`, wiki/pages/web-ui/browser-check.md), and
compared with a plain CodeMirror editor.

## Release notes
The merge view supports undo and redo; long project paths no longer widen the page.

## Log
- 2026-10-13: created by the Leader from the owner's decisions after the milestone 4 test; folds in proposed
  `merge-view-undo`, `merge-view-multiline-insert` and `long-path-header-wrap`. Milestone 5, wave 1, in parallel with
  TSK-048 and TSK-021.
- 2026-10-13: librarian batch e1f9a03 set `wiki:` and Must read. Dispatched to worker (worktree), milestone 5 wave 1. Leader: the stale line in wiki/pages/web-ui/README.md about LF markers in CRLF files is this task's to update (TSK-048 cannot touch web-ui pages).
- 2026-10-13: submission d92823f on task/TSK-049-merge-view-corrections (undo/redo with `@codemirror/commands`, kept
  line endings restored by undo through `invertedEffects`; the multi-line `insertText` cause is in CodeMirror's DOM
  read-back after a select-all — a plain CodeMirror loses the insertion too — and ctxm now handles a multi-line
  `insertText` itself; long paths wrap). Leader: the edit to wiki/pages/development/web-toolchain.md (outside scope,
  records the new package) is accepted. Worker's lines:
  Wiki: must-read wiki/pages/web-ui/README.md — the Line endings rule: untouched lines keep their ending, every other break is the file's style; updated its marker sentence to cover both marker shapes
  Wiki: must-read wiki/pages/web-ui/browser-check.md — revert arrows act on `mousedown`, and the m4 driver's INSERT/REPEAT modes; used both to reproduce
  Wiki: must-read wiki/pages/core/formats/conflict-markers.md — marker lines end in `\n` also in a CRLF file (before TSK-048), so the editor keeps them as LF while untouched
  Wiki: must-read wiki/pages/web-ui/testing.md — `EditorView.findFromDOM(.cm-merge-a)` gives the result editor; `dispatch` edits it as typing would
  Wiki: also used wiki/pages/development/web-toolchain.md, wiki/pages/web-ui/structure.md, docs/web-ui.md (adding a package with `npm install --package-lock-only`)
  Wiki: created wiki/pages/web-ui/merge-view.md (undo and kept line endings, marker shapes, multi-line insertion with the evidence, long paths)
  Wiki: updated wiki/pages/web-ui/README.md (now 588 words; new table row, marker sentence, CSP bullet trimmed), wiki/pages/web-ui/browser-check.md (600 → 559 words; the insertText finding moved to merge-view.md; INSERT modes described correctly: `native` is the real clipboard, `1` is insertText), wiki/pages/web-ui/structure.md, wiki/pages/web-ui/testing.md (keymap keys in happy-dom need `keyCode` with Shift), wiki/pages/development/web-toolchain.md
  Wiki: saved ~15 min (browser-check.md — the ready-made driver and the mousedown trap) | cost ~10 min (why Ctrl+Shift+Z did nothing in happy-dom: CodeMirror's keymap needs `keyCode` when Shift is held)
  Dependency: @codemirror/commands ^6.11.1 — undo/redo history and its keymap for the merge view's result editor — alternatives: writing a history by hand (it would duplicate first-party code and still need `invertedEffects`-style hooks) — one new lock entry; its dependencies (@codemirror/language, state, view, @lezer/common) were already in the lock; MIT, no install scripts, first-party CodeMirror; adds a little to the bundle
- 2026-10-13: dispatched to reviewer, review round 1.
- 2026-10-13: review round 1: PASS (non-blocking: no happy-dom test with the page's selection ahead of CodeMirror's;
  merge-view.md could say the plain-CodeMirror symptom differed). Reviewer's lines:
  Dependency: @codemirror/commands 6.11.1 — accepted — I accept it myself; it does not go to the owner. It is needed for undo. Writing our own history would copy first-party code. It adds one lock entry with a pinned integrity hash. Its dependencies (@codemirror/language, state, view, @lezer/common) were already in the lock. MIT, no install scripts, the same maintainer as the CodeMirror packages already accepted in TSK-020. The bundle grows a little. It is already recorded in wiki/pages/development/web-toolchain.md.
  Wiki: must-read wiki/pages/web-ui/README.md — Line endings rule: untouched lines keep their ending, every other break is the file's style; checked that the undo restore keeps that and that only the marker description sentence changed
  Wiki: must-read wiki/pages/web-ui/browser-check.md — revert arrows act on `mousedown` (the component test dispatches mousedown on `.cm-merge-revert button`), and INSERT modes of the m4 driver
  Wiki: must-read wiki/pages/core/formats/conflict-markers.md — the core's inserted break and markers end in `\n` also in a CRLF file (pre-TSK-048), so both marker shapes must show one per line
  Wiki: must-read wiki/pages/web-ui/testing.md — `EditorView.findFromDOM(.cm-merge-a)` gives the result editor and `dispatch` edits it as typing would; used to judge the new component tests
  Wiki: read wiki/guidelines.md (600-word limit, front matter, rule lines), wiki/pages/web-ui/merge-view.md (new, 469 words), wiki/pages/development/web-toolchain.md
  Wiki: missing — what CodeMirror's history does with state kept beside the text (invertedEffects, grouped events); noted in agents/reviewer/codemirror-history-inverted-effects.md
  Wiki: saved ~5 min (testing.md — how the merge view runs in happy-dom) | cost ~5 min (checking whether Svelte component styles stay within the CSP; they go into the external CSS file, as vite.config.ts says)
- 2026-10-13: merged into main (e2e7594); scripts/check.sh ok.
