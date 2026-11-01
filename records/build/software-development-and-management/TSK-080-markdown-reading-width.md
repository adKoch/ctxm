---
id: TSK-080
title: "Web UI: rendered Markdown text keeps a comfortable line length"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-080-markdown-reading-width
depends_on: []
scope: [web/src/lib/markdown/**, web/tests/markdown*.test.ts, web/tests/description*.test.ts, docs/web-ui.md, wiki/pages/web-ui/markdown.md, wiki/pages/web-ui/screens/shell.md]
wiki:
  - wiki/pages/web-ui/description.md   # the template description uses the same MarkdownView; its test file is in scope
  - wiki/pages/web-ui/screens/look.md   # tokens, themes, contrast test: any new class or custom property
  - wiki/pages/web-ui/screens/wrapping.md   # how long text wraps elsewhere; do not disturb it
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub's Markdown samples and how a test reaches a screen
  - wiki/pages/web-ui/checks/browser-check.md   # looking at the page in headless Chrome at 1900/1280/400 px
  - wiki/pages/development/web-gotchas.md   # web toolchain traps
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - owner (acceptance of v0.3.0-rc.1)
approved_by: adam koc (chat, 2026-11-01 — "Cap text, left-aligned (Recommended)", "In 0.3 as rc.2 (Recommended)", REQ-003 §2.7)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/markdown.md   # the preview's parts and its Layout section (table scroll, wrapping): the closest model
- wiki/pages/web-ui/screens/shell.md   # the frame: no page max-width, content fills the window, narrow layout, no sideways scroll

## Goal
On a wide window, rendered Markdown (a file's Preview and a template's description) is easy to read: its paragraphs,
lists and headings stop at about 80 characters per line, aligned with the page's left edge, while wide tables and
code blocks may still use the full width (REQ-003 §2.7, owner's choice).

## Acceptance criteria
```gherkin
Scenario: prose keeps a comfortable line length
  Given a Markdown fragment with long paragraphs, lists and headings, in a window about 1900 px wide
  When I open its Preview, and a template whose description has long paragraphs
  Then each line of text holds at most about 80 characters and starts at the page's left content edge

Scenario: wide tables and code blocks keep their room
  Given a Markdown fragment with a wide table and a long code block
  When I open its Preview on a wide window
  Then the table and the code block may use the full content width, and the page has no sideways scroll

Scenario: everything else is unchanged
  Given the Original view, the editors, the diffs, the merge view and a 400 px window, light and dark
  When I look at them
  Then they look as before, and scripts/check.sh passes, including the contrast test and the CSP check
```

## Constraints
- ADR-018 unchanged (no inline style; classes only). REQ-002 §3 (400 px, no sideways page scroll).

## Out of scope
- Any other width, the page frame, fonts or colours.

## Testing notes
- A packaged `ctxm serve` or the Vite stub (`markdown/RULES.md` has a table and code) at about 1900, 1280 and 400
  px, light and dark; a template with a long description.

## Release notes
- Rendered Markdown keeps a comfortable line length on wide windows.

## Log
- 2026-11-01: written by the Leader from the owner's feedback while accepting v0.3.0-rc.1 (REQ-003 §2.7). Fix for
  rc.2. Librarian references before dispatch.
- 2026-11-01: librarian batch 7ff68e0 set `wiki:` and Must read (no flags). Gap: shell.md says "The page has no max-width"; Leader added shell.md to the scope so the wiki states the reading-width cap. Dispatched to worker (worktree).
- 2026-11-01: submission 12d6df5 (one scoped rule in MarkdownView: prose `max-width: 55ch`, which holds about 78–86
  Geist characters; top-level tables and code blocks keep the full width; nested ones are capped with their parent;
  checks pass; Chrome 39 PASS at 1900/1280/400 px light and dark). browser-check.md edited outside scope (a
  description line, worker role allowance). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/markdown.md — MarkdownView's `<style>` reaches the built nodes through `:global` under `.markdown`, and a wide table scrolls inside itself (`overflow-x: auto`); the new rule sits beside these and keeps them
  Wiki: must-read wiki/pages/web-ui/screens/shell.md — the page has no max-width and fills the window (TSK-065), so the cap belongs to MarkdownView only and the frame is untouched
  Wiki: read wiki/pages/web-ui/screens/look.md, wiki/pages/web-ui/description.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md, wiki/pages/testing/probes/server-probes.md
  Wiki: also used agents/tester/m1-lib.mjs, agents/tester/r03-m1-setup.sh, agents/tester/r03-m2-setup.sh (copied the Chrome/server helper; library and description setup)
  Wiki: updated wiki/pages/web-ui/markdown.md, wiki/pages/web-ui/screens/shell.md, wiki/pages/web-ui/checks/browser-check.md
  Wiki: saved ~15 min (checks/browser-drivers.md pointing to the ready m1-lib.mjs helper) | cost ~5 min (the Vite stub has no long-paragraph sample, so I set up a small library for `ctxm serve` instead)
- 2026-11-01: dispatched to reviewer, review round 1.
- 2026-11-01: review round 1 PASS on 12d6df5. Note: a table or code block inside a list item or blockquote is capped
  with its parent (acceptance covers top-level ones). Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/markdown.md — MarkdownView's `<style>` reaches the built nodes through `:global` under `.markdown`, and a wide table scrolls inside itself; I checked that the new rule leaves the table rule in force
  Wiki: must-read wiki/pages/web-ui/screens/shell.md — the page has no max-width and fills the window (TSK-065); I checked that the frame and `app.css` are untouched and the cap sits only in MarkdownView
  Wiki: read wiki/pages/web-ui/checks/browser-check.md (diff only); REQ-003 §2.7
  Wiki: saved ~5 min (web-ui/markdown.md, Layout section told me where the styling sits)
- 2026-11-01: merged into main.
