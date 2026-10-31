---
id:
title: "Web stub: serve the Markdown samples as fragments on the Vite dev server"
status: done in TSK-077
requirement: REQ-003
release: 0.3
milestone:
branch:
depends_on: [TSK-071]
scope: [web/stub/library.ts, docs/web-ui.md, wiki/pages/web-ui/checks/stub-and-tests.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-071 worker]
approved_by:
---
## Goal
The Vite dev server with the stub shows a rich Markdown fragment and a hostile Markdown fragment, so the Markdown
preview can be checked in a browser without building a library for `ctxm serve`. Today TSK-071's samples
(`MARKDOWN_FILE`, `HOSTILE_MARKDOWN` in `web/stub/examples.ts`) reach the tests only: every Markdown fragment the
stub serves holds the same short hostile text (`HOSTILE_CONTENT`), and `web/stub/library.ts` (outside TSK-071's
scope, reserved for TSK-072) decides what each fragment holds. TSK-071's testing notes ask for both kinds on the dev
server.

## Acceptance criteria
```gherkin
Scenario: the dev server offers both Markdown samples
  Given the Vite dev server with the stub
  When I open a template's fragments
  Then one Markdown fragment holds MARKDOWN_FILE and another holds HOSTILE_MARKDOWN, and the existing fragments are unchanged
```

## Out of scope
- The preview itself (TSK-071).

## Testing notes
- The Vite dev server (`docs/web-ui.md`), the fragment screen's Preview.

## Release notes
- None (test support).
