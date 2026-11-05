---
covers: [web/**]
reviewed: 2026-11-05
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
