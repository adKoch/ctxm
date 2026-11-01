---
covers: [agents/tester/r03-*, agents/tester/m1-lib.mjs, tests/e2e/tests/m2_scenarios_03.rs]
reviewed: 2026-11-01
---
# Browser drivers of release 0.3

The tester's scripts for the 0.3 milestone tests; all build on `m1-lib.mjs` (`browser-drivers.md`, `browser-check.md`).
- Milestone 1 (fonts, Markdown preview): `r03-m1-setup.sh` builds the `mdt` template (rich and hostile Markdown, a
  `.markdown` file, a non-Markdown file); `r03-m1.mjs` drives it; `r03-m1-fallback.mjs` blocks the font files
  (`Network.setBlockedURLs`) and checks the text stays readable.
- Milestone 2 (Compose, description): `r03-m2-setup.sh` adds templates `a`, `b`, `c`, a clashing one and a plain and a
  hostile description. `r03-m2.mjs` drives a packaged `ctxm serve` over a real library: a mouse drag by
  `Input.dispatchMouseEvent`, keyboard moves, follow per source, the clash, Edit / Save, a stale save, 400 px dark.
  `r03-m2-stub.mjs` drives the same screens on the Vite dev server with the stub, through a `fakevite.sh` wrapper that
  starts `vite --port <n> --strictPort`.
- `m4-browser.mjs` with `MORE=1` is stale for Compose since TSK-073 (it clicks the removed link / copy radios).
- The milestone's scenarios also run as Rust e2e tests: `tests/e2e/tests/m2_scenarios_03.rs`.
