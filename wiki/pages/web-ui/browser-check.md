---
covers: [web/**]
reviewed: 2026-10-13
---
# Checking the page in a real browser

From TSK-020: how the merge view was checked under the page's CSP against `ctxm serve`. Setting up and stopping the
server: `../testing/probes/server-probes.md`.

## A conflicted project from the CLI
In a script (the agent shell refuses a command line that sets `HOME`): `ctxm library init` on a temporary
`CTXM_LIBRARY`; a template `rust` with a `replace` fragment `CLAUDE.md`; commit (set `GIT_AUTHOR_*` and
`GIT_COMMITTER_*`); `echo y | ctxm -C <project> apply rust`; edit the project's `CLAUDE.md`; change the same line in
the library and commit; `echo y | ctxm -C <project> update` leaves it `conflicted`. Afterwards
`ctxm -C <project> status` shows whether the UI's resolution reached the lock.

## Driving Chrome without npm packages
The host has `google-chrome`; Node 24 (the dev shell's) has a global `WebSocket`, so the DevTools protocol needs no
package:
- Start `google-chrome --headless=new --remote-debugging-port=0 --user-data-dir=<temporary folder> about:blank` and
  read `DevTools listening on ws://...` from its stderr.
- `Target.createTarget`, then `Target.attachToTarget` with `flatten: true`; send page commands with that
  `sessionId`. Enable `Log`, `Runtime` and `Page`.
- `Page.addScriptToEvaluateOnNewDocument` with a `securitypolicyviolation` listener that collects
  `violatedDirective` and `sample` into a global: injected scripts are not subject to the page's CSP.
  `Log.entryAdded` with source `security` carries the same violations as console text.
- `Page.navigate` to the address `ctxm serve` printed; click with `Runtime.evaluate` (find the button by text or
  `aria-label`); type into the merge view by focusing `.cm-merge-a .cm-content`, a `Input.dispatchKeyEvent` with
  `commands: ["selectAll"]`, then `Input.insertText`.
- Control: `document.body.setAttribute('style', ...)` must show up as a `style-src-attr` violation; if it does not,
  the listener is not working.
- Kill the Chrome process the script spawned (its handle), never by name.

## What it showed
- The CSP header is the contract's; the merge view opened with its chunks highlighted, spacers sized and the
  revert arrows placed; review, confirm and the status after it worked; no CSP violation.
- CodeMirror sets inline sizes with `style.cssText` and `style.height` (CSSOM), which `style-src` does not govern;
  only `style` attributes from markup or `setAttribute` are blocked.
- Chrome asks for `/favicon.ico`, which the server answers 404 (one console error, harmless).
- Not checked: Firefox, Safari.

## Learned at the milestone 4 test
- A ready-made driver: `agents/tester/run-m4-browser.sh <scratch>` (setup `m4-setup.sh`: LF, CRLF and tab-indented
  conflicts, an incoming update, a missing project; driver `m4-browser.mjs`). It ends with `ctxm status` on the project.
- The merge view's revert arrows act on `mousedown`; a script's `.click()` does nothing. Dispatch a `MouseEvent`
  `mousedown` on `.cm-merge-revert button`.
- `Runtime.evaluate` with `returnByValue` fails ("Object reference chain is too long") when the expression returns a
  DOM node; return `!!node`.
- A multi-line `Input.insertText` into the editor leaves an extra empty line after the first line in about half the
  runs (15 of 30; LF and CRLF files alike, and the extra line reaches the reviewed content). Typing each line with an
  Enter key event never did, and a paste did not either: 60 of 60 clean, 30 with a synthetic `ClipboardEvent('paste')`
  carrying a `DataTransfer` and 30 with the real clipboard (`navigator.clipboard.writeText`, then a key event with
  `commands: ["paste"]`). So drive multi-line text with Enter events or a paste, never `insertText`.
- Hostile names: the library refuses a template target holding RLO or ZWSP ("a control or invisible character"), but
  accepts NBSP, so only a project folder (all three) and a file name with NBSP reach the UI; RLO and ZWSP in file
  content do. `m4-hostile-setup.sh` builds such a project; `MORE=1 run-m4-browser.sh <scratch>` drives preview, compose
  (link, copy, three refusals) and the hostile project; `INSERT=paste|native|1 REPEAT=n` repeats the paste check.
- The `Log` domain also reports the control `setAttribute('style')` violation: one `security` entry is the control.
