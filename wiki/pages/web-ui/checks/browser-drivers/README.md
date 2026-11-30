---
covers: [scripts/browser-check.sh, scripts/browser/**, agents/tester/m1-*, agents/tester/m4-*, agents/tester/m2-*, agents/tester/m5-*, web/**]
reviewed: 2026-11-29
---
# Browser drivers and what the tests taught

The scripts that drive the web UI in the flake's Chromium, where they live, and the lessons that still hold. The
basics (a conflicted project, the DevTools protocol, the CSP control): `../browser-check.md`.

- **Rule (REQ-012 §3; `.claude/rules/nix.md` rule 1):** the real-browser check uses the flake's browser, never one of
  the host's.

## Where they are
- `scripts/browser-check.sh [driver ...]` enters the flake's `browser` shell and runs the drivers of
  `scripts/browser/drivers/` in `$CTXM_CHROMIUM` (`docs/scripts.md`, The browser check: the drivers, the output
  folder, the exit codes). No `google-chrome` is looked for.
- Every run starts with the kill check, alone: a real browser must end when the process that started it is KILLed
  (`kill-check.md`).
- Each driver gets a fresh fixture root (`scripts/browser/fixtures/`), its own `ctxm serve` and its own browser,
  driven over a debugging pipe (no port) and ended with the check (`pipe-and-children.md`); its browser's listeners
  are read again when it ends. The default run takes about 50 s. A driver fails by a `FAIL` line
  (`visit.report.expect`) or an error.
- The default run: `merge-conflicts`, `hostile-names`, `template-versions` and `clash-warning` (`driving.md`), and
  the tour drivers `addresses`, `look` and `keyboard` (`screens-tour/`). `merge-insertion`
  (`INSERT=text|paste|native REPEAT=n`) repeats the insertion check of `../../editor/merge-view.md`.
- `scripts/browser/lib/` is the library: the browser and the server (`chromium.mjs`, `server.mjs`), the page
  (`page.mjs`, `input.mjs`, `look.mjs`, `focus.mjs`, and `in-page/` for what runs in the page) and steps that know
  ctxm's screens (`screens.mjs`).

## The archive's drivers
`m4-browser.mjs` became `merge-conflicts`, `hostile-names` and `merge-insertion`; `m1-nav`, `m1-look`, `m5-width` and
`m1-ui`'s keyboard walk became the tour drivers; `m1-lib.mjs`, `m2-lib.mjs` and `probe-lib.mjs` became
`scripts/browser/lib/`; `run-r02.sh`, `run-r03.sh` and `run-r04.sh` became the entry script. Every other driver stays in
`agents/tester/` as history and no longer runs as it is: the `m2-flow*`, the `r03-*`
(`archive-drivers/compose-and-markdown.md`), `r05-*` and the `r06*` (`archive-drivers/lineage.md`). What is left of
them, and porting one: `archive-drivers/porting.md`.

## Pages here
| Item | What it covers |
|---|---|
| `extending.md` | Reading order of `scripts/browser/`, its layers, adding a driver or a fixture |
| `archive-drivers/` | The archive's drivers: what the helpers became, which are ported (`porting.md`), the release 0.3 and 0.6 drivers |
| `screens-tour/` | The `addresses`, `look` and `keyboard` drivers: what they check, their controls, adding a screen |
| `boundary.md` | What keeps the browser without a port and the children by path, the fixtures in their root; what must not change |
| `browser-start.md` | What the start gives the browser: its program, the pipe, its throwaway folders, its environment |
| `pipe-and-children.md` | The debugging pipe, what ends the browsers and servers with a killed check, the limits, adding a child |
| `kill-check.md` | The second reading of a browser's listeners and the kill check of every run |
| `fixtures.md` | What a fixture needs first, and what it may write or delete |
| `driving.md` | The hostile-names project and what the UI shows for it; the version and clash drivers; tricks for driving the page |
