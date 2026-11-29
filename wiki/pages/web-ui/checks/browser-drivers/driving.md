---
covers: [scripts/browser/fixtures/hostile.mjs, scripts/browser/fixtures/clashes.mjs, scripts/browser/drivers/hostile-names.mjs, scripts/browser/drivers/template-versions.mjs, scripts/browser/drivers/clash-warning.mjs, scripts/browser/drivers/steps/hostile.mjs, scripts/browser/lib/**]
reviewed: 2026-11-29
---
# Hostile names, versions and clashes, and driving tricks

What the hostile-names, template-versions and clash-warning drivers build and show, and the tricks that make a page
driver work.

## Hostile names
- The library refuses a template target holding RLO or ZWSP ("a control or invisible character") but accepts NBSP, so
  only a project folder (all three) and a file name with NBSP reach the UI; RLO and ZWSP in file content do. The
  fixture `fixtures/hostile.mjs` builds such a project.
- The UI shows them escaped (`\u{202e}`); `hostile-names` fails on a raw one. Compose uses the per-source Follow
  toggles: a link turns every one on, a copy leaves them off.
- The `Log` domain reports the control violation too: one `security` entry is the control.

## Versions and clashes
- `template-versions` (REQ-010 §2.7; `../../screens/template-versions.md`): on the hostile template, ArrowDown on
  the Version selector opens 1.1, then 1.0, each at its own address, the focus kept on the selector; a reload, back,
  back and forward come to the version with the selector's chosen words and the page's "Version <v>" agreeing; Tab
  to "Show the latest" and Enter put the focus on the new, shown selector; after Stay on the leave question the
  selector shows Latest and the edit is kept. Each step expects the target escaped; CSP is checked on the document
  before the reload and after it.
- `clash-warning` (REQ-010 d, amendment 1; `../../screens/views/draft.md`): on `fixtures/clashes.mjs`, the incoming
  changes ("No newer release removes this clash."), the draft ("Moving to lua@1.1 removes it; …"), and the incoming
  changes of a library that lost the tree of a release the remedy check opens: the real server's `unread` state
  ("clashes not read") with no test hook. Each project's folder holds the hostile name, shown escaped.
- Seeded breaks they failed on (2026-11-29, built into the served page, then reverted): the selector's `value`
  fixed to the latest (`template-versions`, 7 verdicts); the build before the T-5 fix (its focus and Stay
  verdicts); the remedy words changed and the unread note hidden (`clash-warning`, both cases).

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
