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
| `browser-frame-checks.md` | The 1280 and 400 px runs, before-and-after screenshots, line-length counts, phone width and dark theme on the stub |
| `browser-drivers.md` | The tester's browser scripts; lessons of the milestone 4 and 0.1 tests |
| `browser-drivers-0-3.md` | The tester's drivers for release 0.3: fonts, Markdown preview, Compose, description |
| `browser-drivers-0-6.md` | Release 0.6 test lessons: API token and path, lineage buttons, Chrome profile path, the rc.3 to rc.7 drivers |
