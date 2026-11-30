---
covers: [web/**, scripts/browser/lib/**]
reviewed: 2026-11-27
---
# Checking the page in a real browser

From TSK-020: how the merge view was checked under the page's CSP against `ctxm serve`. Setting up and stopping the
server: `../../testing/probes/server-probes.md`.

## A conflicted project from the CLI
In a script (the agent shell refuses a command line that sets `HOME`): `ctxm library init` on a temporary
`CTXM_LIBRARY`; a template `rust` with a `replace` fragment `CLAUDE.md`; commit (set `GIT_AUTHOR_*` and
`GIT_COMMITTER_*`); `echo y | ctxm -C <project> apply rust`; edit the project's `CLAUDE.md`; change the same line in
the library and commit; `echo y | ctxm -C <project> update` leaves it `conflicted`. Afterwards
`ctxm -C <project> status` shows whether the UI's resolution reached the lock.

## Driving Chromium without npm packages
The browser is the flake's, never the host's: the `browser` shell gives its path as `CTXM_CHROMIUM`
(`../../architecture/toolchain/shells.md`). Node 24 (the dev shell's) speaks the DevTools protocol over the pipe itself
(`devtools.mjs`), so it needs no package. `scripts/browser/lib/` does every step below (`browser-drivers/README.md`):
- Start the browser with `startBrowser` (`scripts/browser/lib/chromium.mjs`): `$CTXM_CHROMIUM --headless=new
  --remote-debugging-pipe --user-data-dir=<throwaway folder> about:blank`, by `setpriv` so the kernel ends it with the
  check. DevTools runs on two descriptors only the browser gets; no port is opened and nothing is read from its
  stderr (`browser-drivers/pipe-and-children.md`; what the start gives:
  `browser-drivers/browser-start.md`; what it checks, the listeners: `browser-drivers/boundary.md`).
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
- Stop the browser the script spawned by its handle, never by name, then by PID the processes whose arguments name
  its `--user-data-dir`: its children may outlive it.
- With unsaved changes a `Page.navigate` away hangs on the browser's `beforeunload` question: answer
  `Page.javascriptDialogOpening` with `Page.handleJavaScriptDialog { accept: true }` (TSK-098). A second
  `Page.navigate` sent before the first has left the screen is never answered: wait for `about:blank` in between.

## What it showed
- The CSP header is the contract's; the merge view opened with its chunks highlighted, spacers sized and the
  revert arrows placed; review, confirm and the status after it worked; no CSP violation.
- CodeMirror sets inline sizes with `style.cssText` and `style.height` (CSSOM), which `style-src` does not govern;
  only `style` attributes from markup or `setAttribute` are blocked.
- `/favicon.ico` answers 404 (harmless). Not checked: Firefox, Safari.

## Ready-made drivers
`scripts/browser-check.sh` runs the drivers of `scripts/browser/`; which there are, and what the milestone 4 and
release 0.1 tests learned (revert arrows on `mousedown`, DOM nodes from `Runtime.evaluate`, hostile names):
`browser-drivers/README.md`.

## Checking a frame or style change
The 1280 and 400 px runs, the before-and-after screenshots and the line-length count: `browser-frame-checks.md`.
