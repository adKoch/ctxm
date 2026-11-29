---
covers: [agents/tester/r03-*, tests/e2e/tests/m2_scenarios_03.rs]
reviewed: 2026-11-21
---
# Browser drivers of release 0.3

The tester's scripts for the 0.3 milestone tests; they are history, as all import `m1-lib.mjs`, now
`scripts/browser/lib/` (`../README.md`; porting one: `../extending.md`).
- Milestone 1 (fonts, Markdown preview): `r03-m1-setup.sh` builds the `mdt` template (rich and hostile Markdown, a
  `.markdown` file, a non-Markdown file); `r03-m1.mjs` drives it; `r03-m1-fallback.mjs` blocks the font files
  (`Network.setBlockedURLs`) and checks the text stays readable.
- Milestone 2 (Compose, description): `r03-m2-setup.sh` adds templates `a`, `b`, `c`, a clashing one and a plain and a
  hostile description. `r03-m2.mjs` drives a packaged `ctxm serve` over a real library: a mouse drag by
  `Input.dispatchMouseEvent`, keyboard moves, follow per source, the clash, Edit / Save, a stale save, 400 px dark.
  `r03-m2-stub.mjs` drives the same screens on the Vite dev server with the stub (the tester passes a wrapper that
  starts `vite --port <n> --strictPort` in `web/`; none is kept).
- The driver `hostile-names` (once `m4-browser.mjs` with `MORE=1`) drives Compose too: a link turns every source's
  Follow toggle on, a copy leaves them off.
- Final test: `r03-final.mjs` (Compose in light and dark at 400 and 1280 px; keyboard only from the first Tab to the
  stored
template: name, Add, handle, Follow, Remove, Write / Preview, editor (Tab leaves it), Review, Store; a hostile
  description
  previewed in Compose; a file preview's headings `#` h3, `##` h4; a template description's `#` h4). `run-r03.sh`
  prepared one root per driver and ran every 0.3 driver and the 0.2 ones in parallel (about 1 min); it is now
  `scripts/browser-check.sh`.
- Pitfalls met: a driver's `ok()` must return its result when used as `ok(..) && await next()`; navigate with `goto`
  between
Compose runs (the same hash keeps the confirm step); Chrome's Tab skips disabled Add buttons and `tabTo` walks until the
  focused control's label matches.
- The milestone's scenarios also run as Rust e2e tests: `tests/e2e/tests/m2_scenarios_03.rs`.
