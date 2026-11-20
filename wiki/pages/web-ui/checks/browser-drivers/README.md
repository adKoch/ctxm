---
covers: [agents/tester/run-r02.sh, agents/tester/run-r03.sh, agents/tester/run-r04.sh, agents/tester/m1-*, agents/tester/m4-*, agents/tester/m2-*, web/**]
reviewed: 2026-11-20
---
# Browser drivers and what the tests taught

The tester's ready-made scripts for driving the web UI in Chrome, and the lessons that still hold. The basics (a
conflicted project, the DevTools protocol, the CSP control): `../browser-check.md`. Every driver is in `agents/tester/`
and builds on `m1-lib.mjs` (server, Chrome, `Emulation`, `CONTRAST` for every text node at 4.5:1).

## Which run
- `run-r02.sh <scratch>`: every release 0.2 driver, two fresh roots. `run-r03.sh <scratch> <ctxm>`: the 0.3 set and the
  0.2 ones in parallel (about 1 min; `compose-and-markdown.md`). `run-r04.sh <scratch> <ctxm>`: the 0.3 set plus the
  editor flows `m2-flow1..5.mjs`, each on a root made by `m2-fresh.sh`. Release 0.6 drivers: `lineage.md`.
- `m4-setup.sh` makes LF, CRLF and tab-indented conflicts, an incoming update and a missing project;
  `m4-browser.mjs` resolves the conflicts, so use a fresh root each run. It presses history Back, as the UI has no
  Back button. `m1-setup.sh` adds projects to that root; `m1-nav.mjs` (addresses, reload, hostile names, not found),
  `m1-look.mjs` (contrast in both themes, sideways scroll at 400 px) and `m1-ui.mjs` (badges, filter, shortcuts, Tab
  order) use it.
- Drivers report CSP violations and `Log` entries on every screen (only the favicon 404 shows). The CSP header itself is
  asserted by `server_ui.rs`.

## Hostile names
- The library refuses a template target holding RLO or ZWSP ("a control or invisible character") but accepts NBSP, so
  only a project folder (all three) and a file name with NBSP reach the UI; RLO and ZWSP in file content do.
  `m4-hostile-setup.sh` builds such a project.
- `MORE=1 m4-browser.mjs` (set by `run-r02.sh`) drives preview, compose and the hostile project; compose uses the
  per-source Follow toggles. `INSERT=paste|native|1 REPEAT=n` repeats the insertion check (a synthetic
  `ClipboardEvent`, the real clipboard and a paste key event, or `Input.insertText`).
- The `Log` domain reports the control violation too: one `security` entry is the control.

## Driving tricks
- The merge view's revert arrows act on `mousedown`; a script's `.click()` does nothing. Dispatch a `MouseEvent`
  `mousedown` on `.cm-merge-revert button`.
- `Runtime.evaluate` with `returnByValue` fails ("Object reference chain is too long") when the expression returns a
  DOM node; return `!!node`.
- Wait about 200 ms before trusting a select-all followed by `Input.insertText` (`../../editor/merge-view.md`).
- Set `location.hash` and reload to move in the tab: the same tab keeps the token in `sessionStorage`, only a new tab
  has none. The filter matches what is shown: type `\u{200b}`, not the character.
- Chrome children outlive `chrome.kill()`; stop no process by name.
- `node` is not on the host path: `nix develop -c node <script>`. A setup script is run as `bash <script>`.

## Pages here
| Item | What it covers |
|---|---|
| `compose-and-markdown.md` | The release 0.3 drivers: fonts, Markdown preview, Compose, description |
| `lineage.md` | The release 0.6 drivers: API token, lineage buttons, Chrome profile path, the rc.3 to rc.7 drivers |
