---
covers: [scripts/browser/fixtures/hostile.mjs, scripts/browser/drivers/hostile-names.mjs, scripts/browser/lib/**]
reviewed: 2026-11-22
---
# Hostile names and driving tricks

What the hostile-names driver builds and shows, and the tricks that make a page driver work.

## Hostile names
- The library refuses a template target holding RLO or ZWSP ("a control or invisible character") but accepts NBSP, so
  only a project folder (all three) and a file name with NBSP reach the UI; RLO and ZWSP in file content do. The
  fixture `fixtures/hostile.mjs` builds such a project.
- The UI shows them escaped (`\u{202e}`); `hostile-names` fails on a raw one. Compose uses the per-source Follow
  toggles: a link turns every one on, a copy leaves them off.
- The `Log` domain reports the control violation too: one `security` entry is the control.

## Driving tricks
- The merge view's revert arrows act on `mousedown`; a script's `.click()` does nothing. Dispatch a `MouseEvent`
  `mousedown` on `.cm-merge-revert button`.
- `Runtime.evaluate` with `returnByValue` fails ("Object reference chain is too long") when the expression returns a
  DOM node; return `!!node`.
- Wait about 200 ms before trusting a select-all followed by `Input.insertText` (`../../editor/merge-view.md`).
- Set `location.hash` (`page.goToHash`) to move in the tab: the same tab keeps the token in `sessionStorage`, only a
  new tab has none. The filter matches what is shown: type `\u{200b}`, not the character.
- The UI has no Back button: press history Back (`backLeaving`). Leaving a changed screen asks; `clickLeaving`
  answers "Leave without saving".
- `node` is not on the host path: run a probe as `nix develop .#browser --command node <script>`.
- A probe reads a running check from `/proc` by PID: the tree under `node check.mjs`, the crash handlers (parent 1)
  by the run's folder in their arguments, the listeners with `listenersHeldBy` (`lib/listeners.mjs`).
