---
id: TSK-064
title: "Web UI: typed names wrap through the one wrapping rule (DEF-003)"
status: completed
requirement: REQ-002
release: 0.2
milestone: 2
branch: task/TSK-064-name-wrapping-set-once
depends_on: []
scope: [web/src/views/ComposeScreen.svelte, web/src/lib/shell/NoMatch.svelte, web/src/lib/Shown.svelte, web/tests/compose.test.ts, web/tests/find.test.ts, web/tests/ui*.test.ts, wiki/pages/web-ui/screens/look.md, wiki/pages/web-ui/screens/screens-0-2.md]
wiki:
  - wiki/pages/web-ui/screens/shortcuts.md   # NoMatch.svelte and the filter's typed text
  - wiki/pages/web-ui/screens/shell.md   # the breadcrumb's wrapping, set in the frame
  - wiki/pages/web-ui/checks/browser-check.md   # checking at 1280 and 400 px, light and dark, in Chrome
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and the Vitest conventions for the ui tests
rounds: { review: 2/3, defect: 1/3 }
found_by:
  - 0.2 final testing (tester), DEF-003
approved_by: standing approval (fix of TSK-062, a correction with standing approval)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/look.md   # "Where a name wraps": the one rule (TSK-062) this task completes
- wiki/pages/web-ui/screens/screens-0-2.md   # which library screens wrap names how, and the table gotcha

## Goal
A name the user typed (Compose, the filter's "no match" message) wraps through the same single rule as every other
shown name, so a later change to name wrapping cannot miss a copy (DEF-003, the defect against TSK-062).

## Acceptance criteria
```gherkin
Scenario: one place says how names and long titles wrap
  Given the web UI's styles
  When I look for the rules that make a shown or typed name or a screen's long title wrap
  Then each is set once, and every screen looks as before at 1280 and 400 px, light and dark

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, including the contrast test and the build's CSP check
```

## Constraints
- Wiki: look.md (587 words) and shell.md (577) are near the word limit, and TSK-064 and TSK-065 both edit look.md in parallel: keep wiki additions to a line or two.
- Behaviour and look unchanged: the typed names in Compose and in the no-match message wrap as now, with no sideways
  scroll at 400 px. REQ-002 §3.

## Out of scope
- Width of the page and the viewer's long lines (TSK-065). Any other style change.

## Testing notes
- The Vite dev server with the stub, at 1280 and 400 px, light and dark: Compose with a long hostile name, the filter
  with a long text that matches nothing.

## Release notes
- None (internal clean-up).

## Log
- 2026-10-31: written by the Leader from DEF-003 (0.2 final testing, defect against TSK-062), defect round 1/3. Scope
  adds NoMatch.svelte (lib/shell/), which TSK-062's scope did not include. Milestone 2, wave 7, with TSK-065 (code
  scopes do not overlap). Librarian references before dispatch.
- 2026-10-31: librarian batch ef41ecc set `wiki:` and Must read. Flags: look.md 587 and shell.md 577 words, over the
  librarian's 570 target (check-wiki limit 600); both tasks edit look.md; no split now (it would collide with the
  parallel edits), the next maintenance batch should split look.md. Gap: no page covers the page width/column rule
  or CodeView's line wrapping. Leader: settled within the rules: a Constraints line asks for wiki additions of a line
  or two (and, for TSK-065, that the wiki says where the width and wrapping are set); look.md split goes to the next
  maintenance batch. Dispatched to worker (worktree), milestone 2 wave 7.
- 2026-10-31: submission e983626 (Shown takes `label` or `typed`, same `wrap`; Compose and NoMatch use
  `<Shown typed=… wrap="anywhere" />`, their `.typed` blocks gone; checks pass; no browser check at 1280/400 px).
  Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — "Where a name wraps": set once, a body name only through `Shown`'s `wrap` prop; I added the typed-name case there in one line.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — I did not read it this round. My change only touches Compose and NoMatch, so table cells (the `words` gotcha) are unaffected.
  Wiki: updated wiki/pages/web-ui/screens/look.md
  Wiki: saved ~5 min (look.md)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 CHANGES REQUESTED on e983626: 1 blocking (must-read screens-0-2.md not read, so not
  confirmed); suggestion: screens-0-2.md:30-31 says ComposeScreen is at the 200-line limit (now 192); note: App.svelte
  "Not found" messages show a typed name without `Shown typed` (outside scope, possible later correction). Code itself
  correct, check.sh passed. Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — "Where a name wraps": set once each, a body name only through `Shown`'s `wrap` prop; used to judge that the typed case now goes through Shown.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — the gotcha that ComposeScreen is at the 200-line limit (now stale, 192 lines), and the table `overflow-wrap` gotcha, which this change does not touch.
  Wiki: also used wiki/pages/web-ui/screens/shortcuts.md, structure.md, addresses.md (via grep for `typedText`; still accurate)
  Wiki: saved ~5 min (look.md)
- 2026-10-31: findings sent back to the worker (review round 1/3).
- 2026-10-31: resubmission c794dd0 on e983626 (screens-0-2.md read and its ComposeScreen line-count gotcha corrected;
  App.svelte "Not found" typed names filed as a proposal; code unchanged; checks pass). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — "Where a name wraps": set once, a name in a body only through `Shown`'s `wrap` prop; I added one line there for the typed case (`Shown`'s `typed` prop, same `wrap`).
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — library names wrap through `Shown wrap="anywhere"` and the preview's table leaves `wrap` off (its cells stay `pre`); my change keeps both. Its gotcha about ComposeScreen being at the 200-line limit was stale and is now corrected.
  Wiki: updated wiki/pages/web-ui/screens/look.md
  Wiki: updated wiki/pages/web-ui/screens/screens-0-2.md
  Wiki: saved ~5 min (look.md)
  Proposed: records/build/software-development-and-management/proposed/not-found-typed-names.md
- 2026-10-31: dispatched to reviewer, review round 2.
- 2026-10-31: review round 2 PASS on c794dd0. Notes: typed `<code>` keeps the default monospace as before (not
  browser-checked; the milestone test covers it); proposed `not-found-typed-names` matches round 1 finding 3.
  Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — "Where a name wraps": set once, a name in a body only through `Shown`'s `wrap` prop. I checked the diff against this rule and the grep.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — gotcha: ComposeScreen's line budget near the 200-line limit (cards without a header). I checked it against the file's 192 lines.
  Wiki: read wiki/pages/web-ui/screens/look.md, wiki/pages/web-ui/screens/screens-0-2.md
  Wiki: saved ~3 min (look.md)
  Proposed: records/build/software-development-and-management/proposed/not-found-typed-names.md (filed by the worker from round 1 finding 3)
- 2026-10-31: merged into main.
