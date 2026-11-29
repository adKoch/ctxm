---
covers: [scripts/browser/lib/chromium.mjs, scripts/browser/lib/browser-surroundings.mjs, scripts/browser/lib/kill-check.mjs, scripts/browser/lib/children.mjs, scripts/browser/lib/guards.mjs, scripts/browser/lib/listeners.mjs, scripts/browser/lib/at-exit.mjs, scripts/browser/lib/processes.mjs, scripts/browser/lib/server.mjs, scripts/browser/tests/**, scripts/browser/fixtures/**, scripts/browser-check.sh, scripts/lib/script-tests.sh]
reviewed: 2026-11-29
---
# The browser check's boundary

The check starts browsers and servers, so it crosses a trust boundary (`CLAUDE.md`,
Security); this page says what keeps it in and must stay. The pipe, the children's end and their
limits: `pipe-and-children.md`; the second reading and the kill check: `kill-check.md`.

## What the start gives the browser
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

## What must not change
- **No port (`.claude/rules/network-security.md` rule 5; owner, 2026-11-20: "Pipe, not a port").** No
  `--remote-debugging-port`, no address switch. When the browser first answers, the listening sockets its processes
  hold are read from the kernel (`listeners.mjs`); a TCP one, or a unix one outside its temporary folder, stops it
  before a tab opens; so does a reading without its own socket there, which did not see the browser. They are read
  again when its driver ends (`kill-check.md`).
- **Every long-lived child starts through `startEndingWithCheck`** (`children.mjs`; owner, 2026-11-20: "setpriv
  (util-linux)"): the flake's `setpriv` by path, the program by its whole path, never a bare `spawn`. The kernel
  then ends the child when the check ends, also by a KILL. Fixture commands (`spawnSync`, `git` by name) end by
  themselves, also after a KILL.
- **Stop by PID (`.claude/rules/ctxm-project.md` rule 4).** The process that was started, then the processes of the
  browser's own programs whose arguments carry this run's profile or its crash-handler database. Never by name,
  never a process group.
- **Every stop goes through `stoppedAtExit`**, synchronous: `check.mjs` turns INT, TERM and HUP into an exit. Every
  stop is tried even when one throws; one that cannot finish (a browser process still running, the server still up
  after TERM and KILL) is tried again at the end, then prints one `error: could not stop …` line with the PIDs; the
  check exits 1 with a closing line.
- **Nothing leaves the budget's process group** (`../../../development/script-budgets/must-not-change.md`):
  a `detached` child is refused.
- **The token stays out of logs:** `visit.address` holds it; a log gets `withoutToken(address)`.
- **A guard comes with its abuse case** in `tests/`, starting with `catches:`, in a file named in
  `scripts/lib/script-tests.sh` (the files: `extending.md`). The entry script runs them first; one missing, failing
  or empty starts no browser.
- Two runs share nothing: port 0 for the server, a pipe per browser, a run folder from `mkdtemp`.
- **A fixture deletes only inside its root's library** (`clashes.mjs`, `libraryFile`).

## Limits
- A KILL's leftovers, a KILL that comes too early, the socket a browser keeps: `pipe-and-children.md`.
- Text outside the UI's own fonts renders with the host's fonts.
- Not checked: Firefox, Safari, a host without `/proc` (the flake's platforms are Linux).
