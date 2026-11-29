---
covers: [agents/tester/m1-*, agents/tester/m2-*, agents/tester/m4-*, agents/tester/m5-*, agents/tester/probe-lib.mjs, scripts/browser/lib/**]
reviewed: 2026-11-27
---
# Porting an archive driver

How a driver of the archive's `agents/tester/` maps onto `scripts/browser/`, and which of them are ported; adding a
driver is in `../extending.md`. The archive is history: port from it, never edit it.

## What became what
| Archive (`m1-lib`, `m2-lib`, `probe-lib`) | Now |
|---|---|
| `start(root, ctxm)`, `b.stop()`, `b.close()` | the runner; the driver gets `visit` |
| setup scripts (`m4-setup.sh`, `m1-setup.sh`, …) | a fixture; `conflicts.mjs` and `hostile.mjs` are the first two |
| `b.ev`, `b.text`, `b.waitFor`, `b.click` | `page.evaluate`, `page.text`, `page.waitFor`, `page.click` |
| `b.goto(url)`; m2's `b.goto(hash)` | `page.load(url)` or `openApp`; `page.goToHash(hash)`, or `openScreen` for a screen of the tour |
| `location.reload()`, `history.back()`, `history.forward()` | `page.reload()`, `page.back()`, `page.forward()`, then `shownScreen` |
| `b.size`, `b.setSize`, `b.scheme`, `CONTRAST` | `setSize`, `setPhoneSize`, `setColorScheme`, `lowContrastTexts`, `sidewaysScrolling` (`look.mjs`) |
| `b.key(…)`, `b.press`, `b.type`, `b.focus` | `press(page, key, { shift })`, `insertText`, `focus` (`input.mjs`) |
| a loop of Tab presses reading `document.activeElement` | `tabStops`, `tabTo`, `focusedControl` (`focus.mjs`) |
| `tools(b)`: `setField`, `typeLines`, `setCM`, `setSelect`, `check` | `setField`, `typeLines`; the other three went, as no driver used them: port them with the driver that does |
| `assert`, `failed`, `b.shot(path)`, `b.csp()` | `visit.report.expect`, the runner, `visit.shot(name)`, `page.cspViolations()` |
| `b.dialogs`, `b.dialogMode.accept` | `page.dialogs`, `page.dialogAnswer` (true by default) |
| `git(root, …)` | `visit.root.git(…)` |

## What is ported
- `m1-nav` (addresses, reload, back and forward, the token) is `addresses`; `m1-look` and `m5-width` (contrast in
  both themes, sideways scroll) are `look`, at 360 px where they used 400; `m1-ui`'s keyboard walk is `keyboard`
  (`screens-tour/`). `m4-browser.mjs` became `merge-conflicts`, `hostile-names` and `merge-insertion`.
- Not ported: `m1-ui`'s badges, filter and shortcuts; `m5-width`'s 1900 px fill and long lines in the file viewer;
  the `m2-flow*` editor flows (no 0.8 milestone needs them); the `r03-*`, `r05-*` and `r06*` drivers.
- An archive driver hard-codes `google-chrome` and expects a root from an archive setup script, so none runs as it
  is. Its expectations are the useful part: read its `ok(…)` lines, then write them as `visit.report.expect`
  verdicts on a fixture.
