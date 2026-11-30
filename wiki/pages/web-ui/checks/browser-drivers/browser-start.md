---
covers: [scripts/browser/lib/chromium.mjs, scripts/browser/lib/browser-surroundings.mjs, scripts/browser/lib/guards.mjs]
reviewed: 2026-11-30
---
# What the start gives the browser

The program, the descriptors, the folders and the environment the check starts each browser with, and why; what must
stay as it is: `boundary.md`.

## The start
- The binary is `CTXM_CHROMIUM`, refused unless it is `/nix/store/<hash>-chromium-<version>/bin/chromium`, the form
  the `browser` shell exports. It is started by `CTXM_SETPRIV`, refused unless it is
  `/nix/store/<hash>-util-linux-minimal-<version>-bin/bin/setpriv`. Nothing is looked up on `PATH`.
- `--remote-debugging-pipe`: DevTools on two descriptors only the browser gets. The check opens no port.
- A fresh profile and home inside the driver's folder under `.cache/browser-check/`, refused elsewhere, and a
  temporary folder in `/tmp`: the browser makes a socket there and a socket's path holds 108 bytes, so a long
  `TMPDIR` ends it with "Socket path too long".
- An environment of four variables: that home, that folder, and two bus addresses no bus answers. Given the host's
  own, it takes a shutdown inhibitor on the system bus and writes `~/.config/chromium` and `~/.cache/fontconfig`.
- `--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1`: without it the browser opens connections to its
  maker's servers at start; with it a run opens none outside loopback.
