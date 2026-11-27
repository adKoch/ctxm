---
covers: [scripts/browser/**, scripts/browser-check.sh]
reviewed: 2026-11-27
---
# Adding a browser driver

How to read `scripts/browser/`, add a driver or a fixture to it, and port a driver of the archive; what must stay as
it is: `boundary.md`.

## Reading the code
1. `scripts/browser-check.sh`: the `browser` shell, the budget, the guards' tests, then `check.mjs`.
2. `check.mjs`: which drivers, the run's folder, the summary, the exit code.
3. `drivers/index.mjs`, then `drivers/merge-conflicts.mjs` top to bottom; `drivers/hostile-names.mjs` is the second
   case: one more fixture, the same steps.
4. `lib/driver-run.mjs`, `lib/visit.mjs`, `lib/chromium.mjs` with `lib/guards.mjs` and `lib/children.mjs`: how a
   driver gets its root, server and browser, and how they are stopped (`pipe-and-children.md`).
5. `lib/page.mjs`, `input.mjs`, `look.mjs`, `screens.mjs`: what a driver can do.

## The layers
- **Ports** (effects): `lib/chromium.mjs`, `lib/server.mjs`, `lib/devtools.mjs`, `lib/listeners.mjs`,
  `lib/children.mjs` (starts every child), `lib/processes.mjs` (the process table, a synchronous wait). Each hands
  its stop to `lib/at-exit.mjs`; every `error:` line goes through `lib/terminal.mjs`, which escapes outside text.
- **Decisions** (pure, no browser needed): `lib/guards.mjs`, `lib/run-plan.mjs`. The guards' abuse cases are in
  `tests/`: `guards.test.mjs`, `start.test.mjs`, `children.test.mjs`, `listeners.test.mjs`, `devtools.test.mjs`,
  `at-exit.test.mjs` (`node --test`; doubles in `doubles.mjs`), run by the entry script before any browser starts
  and by `scripts/test.sh`; a new test file is named in `scripts/lib/script-tests.sh`, as both refuse to run when a
  named one is missing (`boundary.md`).
- **Page helpers**: `Page` (read, wait, click, load), `input.mjs` (keys, text, fields), `look.mjs` (size, colour
  scheme, contrast). They know nothing of ctxm.
- **Screen steps**: `lib/screens.mjs` knows ctxm's screens; `drivers/steps/` holds checks drivers share (the CSP
  control and counts).
- **Fixtures**: functions that take a `Root` (`fixtures/root.mjs`) and build on it with the real `ctxm` and `git`.
- **Drivers**: `{ name, inDefaultRun, fixtures, drive }`, and `refuseSettings(environment)` for a driver that reads
  a setting of the host's: called before anything starts.

## A new driver
1. Write `drivers/<name>.mjs` exporting that object and add it to `DRIVERS` in `drivers/index.mjs`.
2. List its fixtures in order; a new one is a function in `fixtures/` using `root.writeLibrary`, `root.commit` and
   `root.makeProject(project)` and `root.ctxm(project, args, expected status)`. A driver changes its root, so it
   never shares one.
3. `drive(visit)` gets `visit.page`, `visit.address` (load it with `openApp`), `visit.root`, `visit.show(title)` (the
   screen's text into the log), `visit.shot(name)` and `visit.report`. State what must hold with
   `visit.report.expect(held, what)`, reading what can come late with `page.shows(words)` or `page.becomes(expression)`,
   never after a fixed sleep; a refusal is checked on disk too (`visit.root.read`). An error fails the driver too.
4. A step a second driver needs moves to `lib/screens.mjs`; a missing page helper goes into `lib/`.
5. Try it alone: `scripts/browser-check.sh <name>`. A probe that is not a driver imports `lib/visit.mjs`
   (`browseServedRoot`, or `browse` and `page.load` for an address somebody else serves, such as the Vite dev server
   with the stub) and gives it a folder under `.cache/`, `flakeBrowser(process.env)` and `flakeSetpriv(process.env)`;
   the start refuses any other.

## Porting an archive driver
| Archive (`m1-lib`, `m2-lib`, `probe-lib`) | Now |
|---|---|
| `start(root, ctxm)`, `b.stop()`, `b.close()` | the runner; the driver gets `visit` |
| setup scripts (`m4-setup.sh`, `m1-setup.sh`, …) | a fixture; `conflicts.mjs` and `hostile.mjs` are the first two |
| `b.ev`, `b.text`, `b.waitFor`, `b.click` | `page.evaluate`, `page.text`, `page.waitFor`, `page.click` |
| `b.goto(url)`; m2's `b.goto(hash)` | `page.load(url)` or `openApp`; `page.goToHash(hash)` |
| `b.size`, `b.setSize`, `b.scheme`, `CONTRAST` | `setSize`, `setColorScheme`, `lowContrastTexts` (`look.mjs`) |
| `b.key(…)`, `b.press`, `b.type`, `b.focus` | `press(page, key, { shift })`, `insertText`, `focus` (`input.mjs`) |
| `tools(b)`: `setField`, `typeLines`, `setCM`, `setSelect`, `check` | `setField`, `typeLines`, `setEditorText`, `chooseOption`, `setCheckbox` |
| `assert`, `failed`, `b.shot(path)`, `b.csp()` | `visit.report.expect`, the runner, `visit.shot(name)`, `page.cspViolations()` |
| `b.dialogs`, `b.dialogMode.accept` | `page.dialogs`, `page.dialogAnswer` (true by default) |
| `git(root, …)` | `visit.root.git(…)` |
