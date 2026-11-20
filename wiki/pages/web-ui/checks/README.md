---
covers: [web/stub/**, web/tests/**, web/scripts/**]
reviewed: 2026-11-17
---
# Testing and checking the web UI

How the web UI is tested and checked: the contract stub, component tests and the browser.

| Item | What it covers |
|---|---|
| `stub-and-tests.md` | The contract stub: its files and refusals |
| `ui-testing.md` | How the UI is tested: happy-dom, CodeMirror, the merge view |
| `probing-with-vitest.md` | Trying a case with a throwaway Vitest file: how to run it, print, clean up |
| `markdown-checks.md` | How the Markdown preview was tested, what to look at when reviewing it, its test traps |
| `browser-check.md` | Checking the page in headless Chrome against `ctxm serve`: a conflicted project, CSP violations |
| `browser-frame-checks.md` | The 1280 and 400 px runs, before-and-after screenshots, line-length counts, phone width and dark theme on the stub, proving a CSS clean-up changed nothing |
| `browser-drivers/` | The tester's browser scripts and what the tests taught: which run, hostile names, driving tricks, the 0.3 Compose and Markdown drivers, the 0.6 lineage drivers |
