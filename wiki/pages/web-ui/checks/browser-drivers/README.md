---
covers: [scripts/browser-check.sh, scripts/browser/**, agents/tester/m1-*, agents/tester/m4-*, agents/tester/m2-*, web/**]
reviewed: 2026-11-22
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
- Each driver gets a fresh fixture root (`scripts/browser/fixtures/`), its own `ctxm serve` and its own browser,
  driven over a debugging pipe (no port) and ended with the check (`pipe-and-children.md`); the default run takes
  about 25 s. A driver fails by a `FAIL` line (`visit.report.expect`) or an error.
- `merge-conflicts` and `hostile-names` are the default run (`driving.md`); `merge-insertion` (`INSERT=text|paste|native REPEAT=n`)
  repeats the insertion check of `../../editor/merge-view.md`.
- `scripts/browser/lib/` is the library: the browser and the server (`chromium.mjs`, `server.mjs`), the page
  (`page.mjs`, `input.mjs`, `look.mjs` with the 4.5:1 contrast check) and steps that know ctxm's screens
  (`screens.mjs`).

## The archive's drivers
`m4-browser.mjs` became the three drivers above (its plain run, `MORE=1`, `INSERT=…`); `m1-lib.mjs`, `m2-lib.mjs` and
`probe-lib.mjs` became `scripts/browser/lib/`; `run-r02.sh`, `run-r03.sh` and `run-r04.sh` became the entry script.
Every other driver stays in `agents/tester/` as history and no longer runs as it is: it imports a library that moved
and expects a root from an archive setup script. That holds for `m1-nav`, `m1-ui`, `m1-look`, `m5-width`, the
`m2-flow*`, the `r03-*` (`compose-and-markdown.md`), `r05-*` and the `r06*` (`lineage.md`). Porting one:
`extending.md`. No driver here checks yet what they did: addresses and reload, badges and shortcuts, contrast in both
themes, sideways scroll at 400 px, the editor flows.

## Pages here
| Item | What it covers |
|---|---|
| `extending.md` | Reading order of `scripts/browser/`, adding a driver or a fixture, porting an archive driver |
| `boundary.md` | What keeps the browser without a port and in throwaway folders, and the children by path; what must not change |
| `pipe-and-children.md` | The debugging pipe, what ends the browsers and servers with a killed check, the limits, adding a child |
| `compose-and-markdown.md` | The release 0.3 drivers: fonts, Markdown preview, Compose, description |
| `driving.md` | The hostile-names project and what the UI shows for it; tricks for driving the page |
| `lineage.md` | The release 0.6 drivers: API token, lineage buttons, the rc.3 to rc.7 drivers |
