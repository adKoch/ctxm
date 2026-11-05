---
covers: [web/**]
reviewed: 2026-11-02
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
  `commands: ["selectAll"]`, then `Input.insertText`. Enter on a button clicks it only when the `keyDown`
  carries `text: "\r"`.
- Control: `document.body.setAttribute('style', ...)` must show up as a `style-src-attr` violation; if it does not,
  the listener is not working.
  The Log domain then carries one "Applying inline style violates the following Content Security Policy directive"
  entry: that is this control, not a defect; any other one is.
- Kill the Chrome process the script spawned (its handle), never by name; its children outlive it, so stop the PIDs
  `pgrep -f <its --user-data-dir>` lists.
- With unsaved changes a `Page.navigate` away hangs on the browser's `beforeunload` question: answer
  `Page.javascriptDialogOpening` with `Page.handleJavaScriptDialog { accept: true }` (TSK-098).

## What it showed
- The CSP header is the contract's; the merge view opened with its chunks highlighted, spacers sized and the
  revert arrows placed; review, confirm and the status after it worked; no CSP violation.
- CodeMirror sets inline sizes with `style.cssText` and `style.height` (CSSOM), which `style-src` does not govern;
  only `style` attributes from markup or `setAttribute` are blocked.
- `/favicon.ico` answers 404 (harmless). Not checked: Firefox, Safari.

## Ready-made drivers
The tester's scripts and what the milestone 4 and release 0.1 tests learned (revert arrows on `mousedown`, DOM nodes
from `Runtime.evaluate`, hostile names): `browser-drivers.md`.

## Checking a frame or style change
- Run on the Vite dev server at 1280 and 400 px (`Emulation.setDeviceMetricsOverride` for the width): every screen,
  the hostile project and template, no sideways scroll, Tab order Library, Projects, Compose, *Shortcuts*, the crumbs
  (TSK-057).
- A change that must not change the look: screenshot every screen at both widths before and after
  (`Page.captureScreenshot`, each address loaded fresh after `about:blank`) and compare the files byte for byte
  (TSK-061: identical). A `Page.navigate` that changes only the fragment is a `popstate` in the same page, not a load.
- Counting characters per rendered line (TSK-080): walk the text nodes, take each character's
  `Range.getClientRects()[0]` and group by its rounded `top`. In Geist, `80ch` held about 118 letters; `55ch` holds
  78–86. A template's `description` in `template.toml` gives `ctxm serve` a long description to measure.
