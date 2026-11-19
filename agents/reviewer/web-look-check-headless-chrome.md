# Checking the web UI's look (phone width, dark theme) without Playwright

Learned in TSK-163 review (2026-11-19).

- No Playwright package in `web/node_modules`, but `google-chrome` is on the host and Node 22 (in `nix develop`) has
  a global `WebSocket` and `fetch`: enough to drive Chrome over the DevTools protocol with no dependency.
- Start the stub: `nix develop -c bash -c 'cd web && exec node_modules/.bin/vite --port 5199 --strictPort'` in the
  background, save its PID, stop it by that PID afterwards (the `exec` makes the PID the vite process).
- Script: launch `google-chrome --headless=new --remote-debugging-port=9333 --user-data-dir=<tmp>`, take the page
  target from `http://127.0.0.1:9333/json`, then `Emulation.setDeviceMetricsOverride` (width 375, `mobile: true`),
  `Emulation.setEmulatedMedia` with `prefers-color-scheme` `dark`/`light`, `Page.navigate` to
  `http://localhost:5199/#token=<64 a>`, set `location.hash` for the screen, click by `aria-label` through
  `Runtime.evaluate`, `Page.captureScreenshot` with `captureBeyondViewport: true`. Compare
  `document.documentElement.scrollWidth` with `innerWidth` to catch horizontal overflow.
- Kept as an example in the TSK-163 worktree: `agents/reviewer/tmp-task/shot.mjs` (ignored by git; copy it).
- Takes about 1 minute for 7 screenshots; read the PNGs with the Read tool.
