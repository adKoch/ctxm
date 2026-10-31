---
id: TSK-071
title: "Web UI: Markdown files shown rendered, with an Original / Preview switch"
status: submitted
requirement: REQ-003
release: 0.3
milestone: 1
branch: task/TSK-071-markdown-preview
depends_on: [TSK-068]
scope: [web/src/lib/markdown/**, web/src/views/FragmentScreen.svelte, web/package.json, web/package-lock.json, flake.nix, scripts/notices/**, THIRD-PARTY-NOTICES, web/tests/markdown*.test.ts, web/tests/browse.test.ts, web/stub/examples.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/look.md   # tokens, building blocks, the contrast test
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and the Vitest tests (examples.ts)
  - wiki/pages/web-ui/checks/browser-check.md   # Chrome check, CSP report
  - wiki/pages/development/web-gotchas.md   # Vite and Vitest traps, invisible characters
  - wiki/pages/development/packaging.md   # notices for the renderer
  - wiki/pages/web-ui/screens/shortcuts.md   # shortcuts never fire while typing
  - wiki/pages/web-ui/screens/structure.md   # web/ layout and conventions
  - wiki/pages/server/local-security.md   # the CSP
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/screens-0-2.md   # closest model: FragmentScreen and the other library screens as built
- wiki/pages/web-ui/contract.md   # CSP and hostile-text rules the renderer must keep
- wiki/pages/development/web-toolchain.md   # adding the renderer through the flake, lock review, the ADR-012 Dependency line

## Goal
A whole Markdown file shown read-only (today the fragment viewer) can be switched between its original text and a
rendered preview, rendered safely, through a part that other screens can reuse for descriptions (REQ-003 §2.1–2.2;
ADR-018 §1). The owner chose "every read-only view"; today the fragment viewer is the only whole-file view.

## Acceptance criteria
```gherkin
Scenario: switch between original and preview
  Given a Markdown fragment with headings, nested lists, a code block, a table and links
  When I open it and choose Preview, then Original
  Then Preview shows them rendered and Original shows the text as before, with line numbers and wrapping

Scenario: only Markdown files have the switch
  Given a fragment that is not Markdown
  When I open it
  Then there is no switch and it shows as before

Scenario: hostile Markdown is safe
  Given Markdown with raw HTML, a script tag, javascript: and data: links, an outside image and hidden characters
  When I preview it
  Then no HTML from the file is live, nothing runs, nothing is loaded from outside, the image shows its alt text and there is no CSP violation

Scenario: the switch works by keyboard and at 400 px
  Given the fragment screen
  When I use only the keyboard, or a 400 px window, light and dark
  Then I can switch, the preview reads well and the page has no sideways scroll

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, including the CSP check, the contrast test and check-notices with the renderer listed
```

## Constraints
- Wiki: `wiki/pages/web-ui/screens/` is at its 10-item limit: add no file directly there; extend an existing page or
  put a new page in a sub-folder, keeping every page under the word limit.
- ADR-018 §1: one vetted renderer, raw HTML off, safe link schemes, no outside images, no inline style or script.
  The renderer is weighed under ADR-012 (`Dependency:` line). REQ-002 §3 otherwise.

## Out of scope
- Diffs and the merge view (stay text). Descriptions (TSK-074). A new screen for project files (not in 0.3).

## Testing notes
- The Vite dev server with the stub: a Markdown fragment, a hostile Markdown fragment, a non-Markdown fragment;
  Chrome light and dark, 1280 and 400 px; the console and the CSP report.

## Release notes
- Markdown files can be shown as a rendered preview.

## Log
- 2026-10-31: written by the Leader from REQ-003 and the v0.3 plan (approved by the owner, 2026-10-31: "approved").
  Librarian references before dispatch.
- 2026-10-31: stub scope is `web/stub/examples.ts` only; TSK-072 (same wave) owns the stub's contract, library and
  middleware files.
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-10-31: dispatched to worker (worktree), milestone 1 wave 2 (TSK-068 merged).
