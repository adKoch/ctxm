---
covers: [web/stub/**, web/tests/**, web/scripts/**, scripts/browser/**]
reviewed: 2026-11-29
---
# Testing and checking the web UI

How the web UI is tested and checked: the contract stub, component tests and the browser.

| Item | What it covers |
|---|---|
| `stub-and-tests.md` | The contract stub: its files and refusals |
| `stub-versions-and-clashes.md` | The stub's template versions, closed queries and plan clashes |
| `ui-testing.md` | How the UI is tested: happy-dom, CodeMirror, the merge view |
| `probing-with-vitest.md` | Trying a case with a throwaway Vitest file: how to run it, print, clean up |
| `markdown-checks.md` | How the Markdown preview was tested, what to look at when reviewing it, its test traps |
| `browser-check.md` | Checking the page in the flake's headless Chromium against `ctxm serve`: a conflicted project, the DevTools steps, CSP violations |
| `browser-frame-checks.md` | The 1280 and 400 px runs, before-and-after screenshots, line-length counts, phone width and dark theme on the stub, proving a CSS clean-up changed nothing |
| `browser-drivers/` | The drivers of `scripts/browser-check.sh` (`scripts/browser/`) and what the tests taught: adding a driver, the boundary of the browser check, the debugging pipe and the children's end, hostile names, fixtures, driving tricks, the archive's 0.3 and 0.6 drivers (`archive-drivers/`) |
