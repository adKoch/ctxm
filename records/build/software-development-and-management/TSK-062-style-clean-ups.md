---
id: TSK-062
title: "Web UI: each style set once — name wrapping, long titles, component colours"
status: completed
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-062-style-clean-ups
depends_on: [TSK-058, TSK-059, TSK-060]
scope: [web/src/views/*.svelte, web/src/lib/*.svelte, web/src/lib/ui/**, web/tests/ui*.test.ts, web/tests/library-look.test.ts, web/tests/project-states.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/shell.md   # the breadcrumb already wraps anywhere; do not set it twice
  - wiki/pages/web-ui/checks/browser-check.md   # light/dark and 1280/400 px checks in Chrome
  - wiki/pages/web-ui/checks/browser-drivers.md   # Chrome driver recipes for dark mode and width
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub's hostile names and an error case for the look
  - wiki/pages/web-ui/contract.md   # ADR-008 marks on diff lines must stay
rounds: { review: 2/3, defect: 0/3 }
found_by:
  - TSK-058 reviewer
  - TSK-059 worker
  - TSK-059 reviewer
approved_by: standing approval (corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/look.md   # closest model: tokens, `component-colours.css`, building blocks and the CSS gotchas (specificity, `#app`)
- wiki/pages/web-ui/screens/screens-0-2.md   # names wrap per screen on `.shown`; `overflow-wrap` in a table gotcha (library side)
- wiki/pages/web-ui/screens/screens-0-2-projects.md   # long titles, narrow-table CSS, DiffLines/ErrorBox colours (project side)

- New wiki content goes in place, no new page: look.md (the `component-colours.css` row and the one wrapping rule), and the
  wrapping lines of screens-0-2.md and screens-0-2-projects.md rewritten to point at it. TSK-061 edits other lines of
  look.md (the `app.css` row), shell.md and addresses.md; TSK-060 adds shortcuts.md: touch only your own lines.

## Goal
Each piece of the new look's styling is set in one place, so a later change to it cannot miss a copy or be silently
overruled: the rule that makes shown names and long titles wrap (proposed `name-wrapping-rule-repeated`, TSK-058
reviewer; TSK-059 review suggestion 2), and the error box's and diff lines' colours, which `component-colours.css`
still repeats from outside (proposed `redundant-component-colours`, TSK-059 worker).

## Acceptance criteria
```gherkin
Scenario: one place says how names and long titles wrap
  Given the web UI's styles
  When I look for the rules that make a shown name or a screen's long title wrap
  Then each is set once, and every screen looks as before at 1280 and 400 px, light and dark

Scenario: one place for a component's colours
  Given the web UI's stylesheets
  When I look for the colours of the error box and of diff lines
  Then each is set once, in its component, and both look as before in light and dark

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, including the contrast test and the build's CSP check
```

## Constraints
- Behaviour and look unchanged: same markup meaning, same colours, the preview table keeps `pre` for its cells.
- CodeMirror's overrides in `component-colours.css` stay. REQ-002 §3.

## Out of scope
- The Back button and the 0.1 shell rules in `app.css` (TSK-061). Any change of colour or layout.

## Testing notes
- The Vite dev server with the stub in light and dark, at 1280 and 400 px (an error, a local diff, hostile names).

## Release notes
- None (internal clean-up).

## Log
- 2026-10-31: written by the Leader from three findings: proposed `name-wrapping-rule-repeated` (TSK-058 reviewer,
  first folded into TSK-061), proposed `redundant-component-colours` (TSK-059 worker), TSK-059 review suggestion 2
  (long-title rule repeated in four project screens; narrow-table CSS in two). Correction, behaviour unchanged,
  standing approval. Wave 5 with TSK-061 (code scopes do not overlap); after TSK-060 (shares the Library and
  Projects screens). Librarian references before dispatch.
- 2026-10-31: librarian batch 3c5ca84 set/rechecked `wiki:` and Must read (no flags; each item names its own wiki lines). Waits for TSK-060.
- 2026-10-31: dispatched to worker (worktree), milestone 1 wave 5.
- 2026-10-31: submission 519b4fe (Shown gets a `wrap` prop; PageHeader wraps titles; component-colours.css keeps only
  CodeMirror rules; 11 copies removed; checks pass; computed styles identical over 168 page states). Trial merge onto
  main 062bff2 (with TSK-061) is clean and check-wiki ok. Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — component-colours.css uses `#app` to outrank component and CodeMirror classes, so its leftover `.error`/`.diff` rules silently overruled ErrorBox/DiffLines. Only the CodeMirror rules are still needed.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — `overflow-wrap: anywhere` in a table shrinks columns to one character. That is why the preview table stays `pre` (no `wrap`) and keeps `overflow-wrap: normal`.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2-projects.md — a title's `.shown` belongs to PageHeader's h2, so the title rule moved into PageHeader. The incoming path cell keeps `break-word` (now `wrap="words"`).
  Wiki: read wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md, wiki/pages/web-ui/checks/stub-and-tests.md, docs/web-ui.md (Manual check against the contract stub)
  Wiki: updated wiki/pages/web-ui/screens/look.md (the component-colours.css row; a new "Where a name wraps" paragraph holding the one wrapping rule; page at 577 words)
  Wiki: updated wiki/pages/web-ui/screens/screens-0-2.md, wiki/pages/web-ui/screens/screens-0-2-projects.md (wrapping lines now point to look.md)
  Wiki: updated wiki/pages/web-ui/editor/merge-view.md (its "Long paths"/"Styles" lines described the removed `section :global(h2 .shown)` rule)
  Wiki: updated wiki/pages/web-ui/checks/browser-drivers.md (recipe: proving a CSS clean-up changed nothing with computed styles before and after)
  Wiki: saved ~10 min (browser-drivers.md / browser-check.md: the DevTools driver without packages and dark-mode emulation) | cost ~5 min (finding addresses for every screen: routes.ts plus the stub API's query parameter names)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 CHANGES REQUESTED on 519b4fe: 1 blocking (look.md: the new "Where a name wraps"
  section puts the colour-rule paragraph under the wrong heading); suggestion: add Shown.svelte to look.md `covers:`;
  nitpick: the specificity gotcha's example is from the removed override. Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — `component-colours.css` prefixes `#app` to outrank Svelte-scoped and CodeMirror classes; I used this to confirm the removed `.error`/`.diff` rules had been overriding ErrorBox/DiffLines and that the components' own values are identical.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — `overflow-wrap: anywhere` in a table shrinks columns; I checked that the preview table's names stay `pre` (no `wrap`) and `.entries` keeps `overflow-wrap: normal`.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2-projects.md — a title's `.shown` belongs to PageHeader's h2, and the incoming path cell uses `break-word`; I checked that both map to PageHeader and `wrap="words"`.
  Wiki: read wiki/guidelines.md, wiki/pages/web-ui/editor/merge-view.md, wiki/pages/web-ui/checks/browser-drivers.md
  Wiki: saved ~5 min (look.md: the `#app` specificity gotcha explained at once why the removed rules had any effect) | cost ~0 min
  Reviewer note: agents/reviewer/trial-merge-read-only.md
- 2026-10-31: findings sent back to the worker (review round 1/3).
- 2026-10-31: resubmission 97fbdc4 on 880e54b (main merged in; look.md section order, `covers:` and the CodeMirror
  gotcha fixed; checks pass). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — the colour rule (both themes, a contrast-test pair, `var(--...)` only) is a section of its own, separate from the name-wrapping rule.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — unchanged this round; the preview table stays `pre` (no `wrap`) because of the table `overflow-wrap` gotcha.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2-projects.md — unchanged this round; PageHeader owns a title's `.shown`.
  Wiki: updated wiki/pages/web-ui/screens/look.md (section order, `covers:`, the CodeMirror gotcha)
  Wiki: saved ~0 min | cost ~0 min
- 2026-10-31: dispatched to reviewer, review round 2.
- 2026-10-31: review round 2 PASS on 97fbdc4. Non-blocking: look.md:39 is 178 characters (librarian reflow).
  Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — the colour rule (both themes, a contrast-test pair, `var(--...)` only) is separate from the name-wrapping rule; I checked it is back under Building blocks and not under "Where a name wraps".
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — the preview table stays `pre` (the table `overflow-wrap` gotcha); unchanged this round, and still true of the code.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2-projects.md — PageHeader owns a title's `.shown`; unchanged this round, and still true of the code.
  Wiki: read wiki/guidelines.md
  Wiki: saved ~3 min (agents/reviewer/trial-merge-read-only.md: the `git merge-tree` recipe from round 1) | cost ~0 min
- 2026-10-31: merged into main.
- 2026-10-31: 0.2 final testing: DEFECT (scenario 1, minor) → DEF-003, fix task TSK-064 (defect round 1/3). Tester's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — "Where a name wraps: set once each, never per screen" is the rule checked
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — a Card body's `overflow-wrap: anywhere` is why the preview table sets `normal`
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2-projects.md — the incoming table uses `wrap="words"`
  Wiki: also used wiki/pages/web-ui/checks/browser-drivers.md, wiki/guidelines.md (rule-line format)
  Proposed: none
