---
covers: [scripts/browser/lib/children.mjs, scripts/browser/lib/devtools.mjs, scripts/browser/lib/chromium.mjs, scripts/browser/lib/listeners.mjs, scripts/browser/lib/server.mjs, scripts/browser/tests/start.test.mjs, scripts/browser/tests/children.test.mjs]
reviewed: 2026-11-27
---
# The debugging pipe and the children's end

How the check drives a browser without a port, what ends its browsers and servers when the check is killed, what
neither covers, and how to add a child. The rules a change must keep: `boundary.md`.

## The pipe
- Chromium with `--remote-debugging-pipe` reads DevTools commands on its descriptor 3 and writes answers and events
  on 4, each a JSON text ended by a zero byte (`devtools.mjs`). It announces nothing: the start is over when it
  answers `Browser.getVersion`, 20 s at most. A browser that ends fails every waiting command at once.
- Only the browser's main process holds its two ends. The check's ends close on exec, so `ctxm serve`, a fixture's
  `ctxm` or `git` and the browser's own children get none.
- A browser holds no TCP listener. It keeps one listening unix socket, `SingletonSocket`, in its temporary folder
  (mode 700): Chromium's "is one already running" socket, which no switch turns off. The start accepts only that one,
  and needs it: a reading without it saw no browser.

## What ends the children
- `startEndingWithCheck(setpriv, command, options)` runs `setpriv --pdeathsig KILL -- <command>`: setpriv asks the
  kernel to KILL the process when the one that started it ends, then becomes the program, so the child's PID is the
  program's and every stop still goes to it.
- A browser also ends by itself when its pipe closes. Its own processes (zygotes, renderers, the crash handlers in
  sessions of their own, which no switch turns off) get no signal; they end with their browser.
- Measured on 2026-11-22 in a default run (2 servers, 2 browsers, 31 processes, 2 loopback listeners): 46 to 58 ms
  after a KILL of the check's Node process nothing of the run ran or listened; take it as within a second. Without
  setpriv both servers and their listeners stayed.

## Limits
- **A KILL in the first millisecond of a child's start**, before setpriv has asked the kernel, leaves that child.
  Measured with `ctxm serve`: left running in 11 of 30 KILLs sent 2 ms after its start began, 2 of 30 at 3 ms, none
  at 0, 1, 4, 6 and 60 ms. A browser in that state still ends, about 0.7 s later, on its closed pipe; a
  `ctxm serve` stays with its loopback listener: stop it by PID. Closing this needs a look at the parent after
  setpriv ran, which setpriv does not do.
- A KILL removes no folder: the run's folder and each browser's `/tmp/ctxm-browser-*` stay; delete them. A stop
  through the script (the budget, Ctrl-C, TERM, a killed shell) removes the browsers' folders.
- The listening sockets are read once, when the browser first answers, from the host's network namespace; one opened
  later is not seen.
- A process of the same user can still reach a browser (its unix socket, its memory); another user or host cannot.

## Adding a child
1. Start it with `startEndingWithCheck(setpriv, [<program's whole path>, ...arguments], { env, stdio })`, the
   `setpriv` handed down from `check.mjs` (`flakeSetpriv`); a bare name or another setpriv is refused.
2. Hand its stop to `stoppedAtExit` before waiting for it to come up (as `server.mjs` does).
3. Give it only the descriptors it needs; a pipe of its own is two more `stdio` entries, as in `chromium.mjs`.
4. Save its test in `tests/children.test.mjs`, like "a server the check started ends when the check's process is
   killed", and show that it fails with `spawn` in place of the port.
