---
id: TSK-055
title: "Web UI: a consistent look in light and dark"
status: completed
requirement: REQ-002
release: 0.2
milestone: 1
branch: task/TSK-055-look-and-theme
depends_on: []
scope: [web/src/app.css, web/src/lib/ui/**, web/tests/ui*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/browser-check.md   # CSP violations in a real browser
  - wiki/pages/web-ui/testing.md   # running the UI tests on the stub
  - wiki/pages/server/local-security.md   # the CSP the look must pass
  - wiki/pages/development/web-toolchain.md   # build and CSP check commands
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/structure.md   # web/ layout and conventions the new ui/ files join
- wiki/pages/web-ui/README.md   # CSP rules: nonce, no inline style, no transitions

## Goal
The web UI has one consistent look to build the screens on: spacing, a type scale, colours, buttons, cards and status
badges, in a light and a dark theme that follow the system setting (REQ-002 §2.2).

## Acceptance criteria
```gherkin
Scenario: light and dark follow the system
  Given the system set to light, then to dark
  When I open any screen of the UI
  Then it uses the matching theme, and text, links, buttons and code read well in both (WCAG AA contrast)

Scenario: status badges carry their word
  Given managed files that are conflicted, modified, unchanged, missing and unreadable
  When their states are shown with the new badges
  Then each badge has its own colour and also shows its state's word

Scenario: building blocks for the screens
  Given the building blocks this task adds (buttons, cards, badges, page header)
  When a later task uses them
  Then they need no inline style and pass the build's CSP check

Scenario: the security policy still holds
  Given the UI built with the new look
  When scripts/build.sh runs and the page is opened from ctxm serve
  Then the build's CSP check passes and the browser reports no CSP violation
```

## Constraints
- REQ-002 §3: hand-written CSS, no new runtime dependency, nothing loaded from outside the page (system fonts only),
  no inline style.
- The screens of 0.1 keep working and keep passing their tests; restyling each screen is TSK-058 and TSK-059.

## Out of scope
- Sidebar, breadcrumb (TSK-057); changing the screens' markup (TSK-058, TSK-059); addresses (TSK-054).

## Testing notes
- The Vite dev server with the stub in a browser with light and dark colour schemes; a contrast checker.

## Release notes
- A new look for the web UI with light and dark themes.

## Log
- 2026-10-31: written by the Leader from the approved v0.2 plan. Wave 1.
- 2026-10-31: librarian batch 99ed939 set `wiki:` and Must read. Dispatched to worker (worktree), milestone 1 wave 1.
- 2026-10-31: submission 93f3313 (tokens.css, controls.css, component-colours.css, Button/Card/Badge/StatusBadge/
  PageHeader, contrast tests, look.md; build, lint, test, check-wiki pass). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the conventions and the table of `src/lib/` components; the new ui/ folder and a "tokens, no literal colours" convention went in there
  Wiki: must-read wiki/pages/web-ui/README.md — CSP: no inline style and no Svelte transitions; the building blocks use neither, and the test asserts no [style]/<style> in their output
  Wiki: read wiki/pages/web-ui/browser-check.md, wiki/pages/web-ui/testing.md, wiki/pages/development/web-toolchain.md (fileURLToPath for reading a file in Vitest)
  Wiki: also used agents/tester/m4-setup.sh and the csp-probe.mjs pattern (adapted into my own probe in agents/worker/tmp-task/)
  Wiki: created wiki/pages/web-ui/look.md
  Wiki: updated wiki/pages/web-ui/README.md, wiki/pages/web-ui/structure.md
  Wiki: saved ~15 min (browser-check.md: driving Chrome over DevTools with no npm package, plus the violation listener and its control) | cost ~5 min (CodeMirror's light/dark theme selectors and their specificity, read in node_modules; now in look.md)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 CHANGES REQUESTED on 93f3313: 1 blocking (literal colours in the dark block of
  component-colours.css, outside tokens and the contrast test; docs claim more than the test covers), nitpick
  status.ts comment, question h1 < h2 undocumented, note on the new structure.md convention line (Leader: within the
  plan, the librarian flag of 99ed939 assigned CSS/theme conventions to this task). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the `src/lib/` component table and conventions; the change adds the `src/lib/ui/` row and a "no literal colour" convention, which finding 1 checks the code against
  Wiki: must-read wiki/pages/web-ui/README.md — the CSP rules (no inline style, no transitions, the nonce); I checked the building blocks and the built CSS against them
  Wiki: read wiki/pages/web-ui/look.md (new), docs/web-ui.md, .claude/rules/clean-code.md
  Wiki: saved ~5 min (look.md: why the `#app` prefix and how CodeMirror's theme selectors rank, which let me check specificity without reading node_modules)
- 2026-10-31: findings sent back to the worker (review round 1/3).
- 2026-10-31: resubmission 8a81554 (review round 1 fixes). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the "a component sets no literal colour" convention is what this fix enforces
  Wiki: must-read wiki/pages/web-ui/README.md — CSP: no inline style; unchanged by this fix
  Wiki: updated wiki/pages/web-ui/look.md (the selection and active line are not drawn, so they are left unstyled; why h1 is smaller than h2)
  Wiki: saved ~0 min | cost ~3 min (whether drawSelection, highlightActiveLine or collapseUnchanged is enabled anywhere: grep in web/src and @codemirror/merge)
- 2026-10-31: dispatched to reviewer, review round 2.
- 2026-10-31: review round 2 PASS on 8a81554. Non-blocking: docs/web-ui.md:10 is 138 characters (cosmetic, left
  as is). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/structure.md — the convention "a component sets no literal colour", which the fix now meets (no hex outside tokens.css in app.css or lib/ui)
  Wiki: must-read wiki/pages/web-ui/README.md — CSP: no inline style and no transitions; round 2 changes nothing here (checks pass, including the CSP check of dist)
  Wiki: read wiki/pages/web-ui/look.md (updated gotchas)
  Wiki: saved ~0 min | cost ~2 min (checking that MergeView's config enables no collapseUnchanged or drawSelection)
- 2026-10-31: merged into main.
