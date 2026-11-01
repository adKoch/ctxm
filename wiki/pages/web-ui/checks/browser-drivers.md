---
covers: [agents/tester/run-r02.sh, agents/tester/m4-*, agents/tester/m1-*, web/**]
reviewed: 2026-11-01
---
# Browser drivers and what the tests taught

The tester's ready-made scripts and what milestone and release tests learned driving the page in Chrome. The basics
(a conflicted project, the DevTools protocol, the CSP control): `browser-check.md`.

## Learned at the milestone 4 test
- A ready-made run: `agents/tester/run-r02.sh <scratch>` (every browser driver, two fresh roots). Setup `m4-setup.sh`: LF, CRLF
  and tab-indented conflicts, an incoming update, a missing project; driver `m4-browser.mjs`.
- The merge view's revert arrows act on `mousedown`; a script's `.click()` does nothing. Dispatch a `MouseEvent`
  `mousedown` on `.cm-merge-revert button`.
- `Runtime.evaluate` with `returnByValue` fails ("Object reference chain is too long") when the expression returns a
  DOM node; return `!!node`.
- A multi-line `Input.insertText` right after a select-all gave an extra empty line before TSK-049, a fault of
  CodeMirror's read-back that ctxm now avoids (`../editor/merge-view.md`). Before trusting a select-all, wait about 200 ms.
- Hostile names: the library refuses a template target holding RLO or ZWSP ("a control or invisible character"), but
  accepts NBSP, so only a project folder (all three) and a file name with NBSP reach the UI; RLO and ZWSP in file
  content do. `m4-hostile-setup.sh` builds such a project; `MORE=1 m4-browser.mjs` (set by
  `run-r02.sh`) drives preview, compose and the hostile project, but its compose part is stale since TSK-073 (it clicks
  the removed link / copy radios: see `browser-drivers-0-3.md`); `INSERT=paste|native|1 REPEAT=n`
  repeats the insertion check (a synthetic `ClipboardEvent`, the real clipboard and a paste key event, or `Input.insertText`).
- The `Log` domain reports the control violation too: one `security` entry is the control.

## Learned at the release 0.1 test
- `m4-browser.mjs` resolves the conflicts: use a fresh `m4-setup.sh` root each run. The 0.2 drivers report CSP violations and
  `Log` entries on every screen (only the favicon 404 shows); the CSP header itself is asserted by `server_ui.rs`.

## Proving a CSS clean-up changed nothing (TSK-062)
On the Vite dev server with the stub (`docs/web-ui.md`; start it with `--port <n> --strictPort`, another agent may
hold 5173), list every screen's address from the stub's API (`fetch` with the Bearer token: templates, their items'
fragments, projects, their conflicted files), then for light/dark × 1280/400 px load each one (via `about:blank`)
and collect `getComputedStyle` plus `getBoundingClientRect` of the elements concerned. Run it before and after the
change and diff the JSON: identical boxes and colours on 42 screens × 4 took about a minute. Key elements by tag and
class without `svelte-*` hashes or classes the change adds, or every element shows as changed.

## Learned at the release 0.2 milestone 1 test
- `m1-lib.mjs` (server, Chrome, `Emulation` for `prefers-color-scheme` and a 400 px window) serves `m1-nav.mjs`
  (addresses, reload, hostile names, not found), `m1-look.mjs` (contrast of every text node in both themes, sideways
  scroll at 400 px) and `m1-ui.mjs` (badges, filter, shortcuts, Tab order); `m1-setup.sh` adds projects to an
  `m4-setup.sh` root. `m4-browser.mjs` presses history Back, as the UI has no Back button.
- Set `location.hash` and reload to move in the tab: a new load of the bare address has no token only in a new tab;
  the same tab keeps it in `sessionStorage`. The filter matches what is shown: type `\u{200b}`, not the character.
- Chrome children outlive `chrome.kill()`; no process is stopped by name.
