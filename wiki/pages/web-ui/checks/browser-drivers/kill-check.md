---
covers: [scripts/browser/tests/call-sites.test.mjs, scripts/browser/lib/kill-check.mjs, scripts/browser/kill-check-holder.mjs, scripts/browser/lib/chromium.mjs, scripts/browser/lib/driver-run.mjs, scripts/browser/lib/guards.mjs, scripts/browser/tests/start.test.mjs, scripts/browser/tests/guards.test.mjs]
reviewed: 2026-11-29
---
# The kill check and the second reading of the listeners

Two checks keep the browser's boundary through a whole run, not only at its start: its listeners are read again when
its driver ends, and every run first shows that a real browser ends when the process that started it is KILLed.

## The second reading
- When a driver ends (`driver-run.mjs`, `endBrowsing`), `refuseLateListeners` reads the browser's listening sockets
  again, with the start's guard: a TCP socket, or a unix one outside its temporary folder, is refused. The browser
  and the server are stopped first; then the check ends with `error: the browser holds a listening socket outside
  its temporary folder (…); it was stopped`, exit 1, and no summary.
- A browser that has ended is not read again: it has no own socket to vouch for the reading, and its stop ends what
  it left. A listener opened and closed between the two readings is not seen.
- Tests: `start.test.mjs` ("a listener opened after the start is refused at the second reading, …"). Probe
  (2026-11-27): a process the guard counts as the browser's opened a TCP listener during a driver; the run ended with
  the refusal, nothing of the browser or that process left, its folders removed.

## The kill check
- `lib/kill-check.mjs` starts `kill-check-holder.mjs` through `startEndingWithCheck`; the holder starts the flake's
  browser with `startBrowser`, as for a driver, and sends the check, on an IPC channel, the browser's folders and its
  own end of the browser's debugging pipe. The check KILLs the holder by its PID and reads `/proc` until no process
  of the browser is left, for one second at most. Its line in the summary is `kill-check`; a failure counts as a
  driver's.
- Holding that pipe end is the point: without it the browser also ends by itself when its pipe closes, so a browser
  started without setpriv would pass too. Measured 2026-11-27: through setpriv every process ended within 38 to
  152 ms; started by a plain `spawn`, all 13 still ran 5 s later with the pipe held, and ended in 80 to 96 ms without.
- A holder's folder that is not the browser's is refused, its pipe end destroyed first: no handle is left open.
- The control first: the browser's processes must run before the KILL.
- Measured 2026-11-22 for a whole default run (2 servers, 2 browsers, 31 processes, 2 loopback listeners): 46 to
  58 ms after a KILL of the check's Node process nothing of the run ran or listened. Without setpriv both servers and
  their listeners stayed.
- What it removes: the profile and home in its folder, and the temporary folder the holder names, only in the browser's
  form `/tmp/ctxm-browser-` and six letters or digits (`refuseTemporaryNotTheBrowsers`; a folder of another form is
  refused and nothing is removed). Tests: `guards.test.mjs`, and `call-sites.test.mjs` for the two guards a caller
  reaches (the second reading in `runDriver`, the folder check in `checkBrowserEndsWithKill`), with doubles for the
  browser and the holder; `runDriver`'s `browse` and `checkBrowserEndsWithKill`'s `start` parameters are the seams for
  them.

## What must not change
- The kill check runs before the drivers and alone, so the second it allows is the browser's, not the load of the
  drivers' browsers.
- The holder's browser starts as a driver's does, through `startBrowser`; a holder that starts it another way checks
  nothing.
- The second reading runs on every driver's end, before its stop, and refuses as the start does.
