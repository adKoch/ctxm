# Proposal: drive Chromium over --remote-debugging-pipe
From: foundation-worker, task REQ-012-1D-browser-drivers (2026-11-21). For the owner.

Proposed: owner to decide on driving Chromium over `--remote-debugging-pipe` instead of a port. Why: no listener at all, so a killed Node process no longer leaves a listener and no local process can drive the browser during a check, and the browser ends when its parent does. Only `lib/devtools.mjs` and the start in `lib/chromium.mjs` change; the plan's boundary text would change with it.
