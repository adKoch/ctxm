---
covers: [scripts/browser/**, scripts/browser-check.sh]
reviewed: 2026-11-30
---
# Adding a browser driver

How to read `scripts/browser/`, and add a driver or a fixture to it; what must stay as it is: `boundary.md`. A screen
for the three tour drivers: `screens-tour/extending.md`. A driver of the archive: `archive-drivers/porting.md`.

## Reading the code
1. `scripts/browser-check.sh`: the `browser` shell, the budget, the guards' tests, then `check.mjs`.
2. `check.mjs`: which drivers, the run's folder, the kill check first (`lib/kill-check.mjs`), the summary, the exit
   code.
3. `drivers/index.mjs`, then `drivers/merge-conflicts.mjs` top to bottom; `drivers/hostile-names.mjs` is the second
   case: one more fixture, the same steps. `drivers/addresses.mjs` is the shortest of the tour drivers.
4. `lib/driver-run.mjs`, `lib/visit.mjs`, `lib/chromium.mjs` with `lib/browser-surroundings.mjs`, `lib/guards.mjs`
   and `lib/children.mjs`: how a driver gets its root, server and browser, how its listeners are read again and how
   they are stopped (`pipe-and-children.md`, `kill-check.md`).
5. `lib/page.mjs`, `input.mjs`, `look.mjs`, `focus.mjs`, `screens.mjs`: what a driver can do; `lib/in-page/`: what
   runs in the page.

## The layers
- **Ports** (effects): `lib/chromium.mjs`, `lib/server.mjs`, `lib/devtools.mjs`, `lib/listeners.mjs`,
  `lib/children.mjs` (starts every child), `lib/processes.mjs` (the process table, a synchronous wait). Each hands
  its stop to `lib/at-exit.mjs`; every `error:` line goes through `lib/terminal.mjs`, which escapes outside text.
- **Decisions** (pure, no browser needed): `lib/guards.mjs`, `lib/run-plan.mjs`. The guards' abuse cases are in
  `tests/` (`node --test`; doubles in `doubles.mjs`, a refusal's kind by `refusedFor` in `refusals.mjs`; which file
  sends which: `guards.mjs`'s header), run by the entry script before any browser starts and by `scripts/test.sh`. A
  new test file is named in `scripts/lib/script-tests.sh`, as both refuse to run when a named one is missing.
- **The kill check** (`lib/kill-check.mjs`, `kill-check-holder.mjs`): the real browser against a KILL, first and
  alone in every run (`kill-check.md`).
- **Page helpers**: `Page` (read, wait, click, load, reload, history), `input.mjs` (keys, text, fields), `look.mjs`
  (size, colour scheme, contrast, sideways scroll), `focus.mjs` (Tab stops, a visible focus). They know nothing of
  ctxm. What they run in the page is a file of `lib/in-page/`, sent by `page.callInPage`.
- **Screen steps**: `lib/screens.mjs` knows ctxm's screens; `drivers/steps/` holds checks drivers share (the CSP
  control and counts, the look's controls, the hostile name, the tour).
- **Fixtures**: functions that take a `Root` (`fixtures/root.mjs`) and build on it with the real `ctxm` and `git`
  (`fixtures.md`).
- **Drivers**: `{ name, inDefaultRun, fixtures, drive }`, and `refuseSettings(environment)` for a driver that reads
  a setting of the host's: called before anything starts.

## A new driver
1. Write `drivers/<name>.mjs` exporting that object and add it to `DRIVERS` in `drivers/index.mjs`.
2. List its fixtures in order, the first making the library (`emptyLibrary`). A new one is a function in
   `fixtures/` using `root.writeLibrary`, `root.commit`, `root.release(template, version)`, `root.makeProject` and
   `root.ctxm(project, args, expected status)`. `apply` and `update` refuse a never-released template, so a fixture
   releases each one after its commit. A driver changes its root, so it never shares one. A fixture's refusal ends
   the whole check.
3. `drive(visit)` gets `visit.page`, `visit.address` (load it with `openApp`), `visit.root`, `visit.show(title)` (the
   screen's text into the log), `visit.shot(name)` and `visit.report`. State what must hold with
   `visit.report.expect(held, what)`, reading what can come late with `page.shows(words)` or `page.becomes(expression)`,
   never after a fixed sleep; a refusal is checked on disk too (`visit.root.read`). An error fails the driver too.
4. A step a second driver needs moves to `lib/screens.mjs`; a missing page helper goes into `lib/`.
5. Try it alone: `scripts/browser-check.sh <name>`. A probe that is not a driver imports `lib/visit.mjs`
   (`browseServedRoot`, or `browse` and `page.load` for an address somebody else serves, such as the Vite dev server
   with the stub) and gives it a folder under `.cache/`, `flakeBrowser(process.env)` and `flakeSetpriv(process.env)`;
   the start refuses any other. It calls `refuseLateListeners()` before `close()`, as the runner does.
