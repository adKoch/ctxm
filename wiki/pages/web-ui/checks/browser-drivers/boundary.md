---
covers: [scripts/browser/lib/chromium.mjs, scripts/browser/lib/guards.mjs, scripts/browser/lib/listeners.mjs, scripts/browser/lib/at-exit.mjs, scripts/browser/tests/**, scripts/browser-check.sh]
reviewed: 2026-11-21
---
# The browser check's boundary

The browser's DevTools port is a listener, so the check crosses a trust boundary (`CLAUDE.md`, Security); this page
says what keeps it in, what a change must keep, and what is not covered.

## What the start gives the browser
- The binary is `CTXM_CHROMIUM`, refused unless it is a path in the Nix store; nothing is looked up on `PATH`.
- A fresh profile and home inside the driver's folder under `.cache/browser-check/`, refused elsewhere, and a
  temporary folder in `/tmp`: the browser makes a socket there and a socket's path holds 108 bytes, so a long
  `TMPDIR` ends it with "Socket path too long" (the hang older notes blamed on a long profile path).
- An environment of four variables: that home, that folder, and two bus addresses no bus answers. Given the host's
  own, it takes a shutdown inhibitor on the system bus and writes `~/.config/chromium` and `~/.cache/fontconfig`.
- `--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1`: without it the browser opens connections to its
  maker's servers at start; with it a run opens none outside loopback.

## What must not change
- **Loopback only (`.claude/rules/network-security.md` rule 5).** `--remote-debugging-port=0` and no address switch.
  The announced address must be `ws://127.0.0.1:<port>/…`, and the kernel's tables (`/proc/net/tcp`, `tcp6`) must
  show that port listening on loopback addresses only; otherwise the browser is stopped before anything connects.
- **Stop by PID (`.claude/rules/ctxm-project.md` rule 4).** The process that was started, then the processes whose
  arguments carry this run's profile or its crash-handler database. Never by name, never a process group.
- **Every stop goes through `stoppedAtExit`**, synchronous: `check.mjs` turns INT, TERM and HUP into an exit, so a
  budget stop or Ctrl-C leaves no browser, server, profile or temporary folder.
- **Nothing leaves the budget's process group** (`../../../development/script-budgets/extending.md`): no `detached`
  spawn.
- **The token stays out of logs:** `visit.address` holds it; a log gets `withoutToken(address)`.
- **A guard comes with its abuse case** in `tests/guards.test.mjs`, starting with `catches:`. The entry script runs
  them first and starts no browser when one fails.
- Two runs share nothing: port 0 for server and browser, a run folder from `mkdtemp`.

## Limits
- Any process of this host can connect to the DevTools port while a browser runs: Chromium asks for no secret. It
  refuses a foreign `Host` and a WebSocket with a foreign `Origin`, so a web page cannot.
- The check's Node process killed outright (KILL, not TERM) leaves its servers and browsers running; stop them by
  PID. A stop through the script (budget, Ctrl-C, TERM, a killed shell) does not.
- Chromium starts its crash handler in a session of its own, outside the process group; no switch turns it off
  (`--disable-crashpad-for-testing` breaks every page load). It ends with its browser, and a stop kills it by PID.
- Text outside the UI's own fonts renders with the host's fonts.
- The `.mjs` files are not covered by `scripts/lint.sh`; they pass Biome with `web/biome.json` when run by hand.
- Not checked: Firefox, Safari, a host without `/proc` (the flake's platforms are Linux).
