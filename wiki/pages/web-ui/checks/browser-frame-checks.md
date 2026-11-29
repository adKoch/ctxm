---
covers: [web/**]
reviewed: 2026-11-29
---
# Checking a frame or style change in Chrome

What to do in a real browser when a change touches the frame, the look or the text width, on top of the driving recipe
in `browser-check.md`.

- Run on the Vite dev server at 1280 and 400 px (`Emulation.setDeviceMetricsOverride` for the width): every screen,
  the hostile project and template, no sideways scroll, Tab order Library, Projects, Compose, *Shortcuts*, the crumbs
  (TSK-057).
- A change that must not change the look: screenshot every screen at both widths before and after
  (`Page.captureScreenshot`, each address loaded fresh after `about:blank`) and compare the files byte for byte
  (TSK-061: identical). A `Page.navigate` that changes only the fragment is a `popstate` in the same page, not a load.
- Counting characters per rendered line (TSK-080): walk the text nodes, take each character's
  `Range.getClientRects()[0]` and group by its rounded `top`. In Geist, `80ch` held about 118 letters; `55ch` holds
  78–86. A template's `description` in `template.toml` gives `ctxm serve` a long description to measure.

## Phone width and dark theme on the stub (TSK-163)
No Playwright package is installed, but Node (`nix develop`) has a global `WebSocket` and `fetch`, so the flake's
Chromium is driven over DevTools as in `browser-check.md`; `scripts/browser/lib/` has the steps ready (`browse` for
an address somebody else serves, `setSize`, `setColorScheme`: `browser-drivers/archive-drivers/porting.md`):
- Start the stub with `nix develop -c bash -c 'cd web && exec node_modules/.bin/vite --port 5199 --strictPort'` in
  the background (`exec` makes the saved PID the vite process; stop it by that PID).
- `Emulation.setDeviceMetricsOverride` (375, `mobile: true`) and `Emulation.setEmulatedMedia` (`prefers-color-scheme`
  `dark` or `light`); `Page.navigate` to `http://localhost:5199/#token=<64 a>`, set `location.hash` per screen, click
  by `aria-label`, `Page.captureScreenshot` with `captureBeyondViewport: true`; read the PNGs.
- Sideways scroll: `document.documentElement.scrollWidth` against `innerWidth`.
- Against the real server instead of the stub: build the UI first (`scripts/build.sh`), then
  `../../testing/probes/server-probes.md` for the setup and the address with the token.

## Proving a CSS clean-up changed nothing (TSK-062)
On the Vite dev server with the stub (`docs/web-ui.md`; start it with `--port <n> --strictPort`, another agent may
hold 5173), list every screen's address from the stub's API (`fetch` with the Bearer token: templates, their items'
fragments, projects, their conflicted files), then for light/dark × 1280/400 px load each one (via `about:blank`)
and collect `getComputedStyle` plus `getBoundingClientRect` of the elements concerned. Run it before and after the
change and diff the JSON: identical boxes and colours on 42 screens × 4 took about a minute. Key elements by tag and
class without `svelte-*` hashes or classes the change adds, or every element shows as changed.
