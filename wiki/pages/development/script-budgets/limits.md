---
covers: [scripts/lib/budget.sh, scripts/lib/budget-group.sh, scripts/lib/budget-signals.sh, scripts/lib/budget-run.sh, scripts/lib/common.sh, scripts/check.sh, scripts/install.sh, scripts/browser/**]
reviewed: 2026-11-30
---
# Limits of the script budgets

What the time budgets of `scripts/` do not cover, and where they surprise.

- `install.sh` has no budget: outside the dev shell, `timeout` would come from the host.
- A stopped step's time includes ending what it had started, so it can be up to 5 s above the time allowed.
- Ctrl-C (or Ctrl-\) pressed again during a stop starts the stop over: the grace counts from the last key, so a
  run deaf to TERM is killed 5 s after it, not sooner.
- After the holder is killed, the run goes on for up to a second, until the watch looks, and then gets the grace.
- `check.sh` measures the run's own budget with `SECONDS`, wall-clock time: a clock set back during a run gives it
  more time (bash has no monotonic clock; each step's clock is monotonic).
- The watch in the run times its grace with `SECONDS` too: a clock set forward during a stop cuts the watch's grace
  short (it only acts when the holder is gone), one set back lengthens it.
- A script in one of the flake's other shells stays in it while `CTXM_SHELL` names it and `CTXM_FLAKE_HASH` is the
  flake's now; both exported by hand are taken at their word (the audit refuses data and tools that are not the lock's,
  `../../security/audit/boundary.md`).
- A stop that arrives while `budget-run.sh` forks the watch (TERM is ignored there for one fork) is not heard by
  the command: it runs until the holder's KILL at the end of the grace.
- The budget is wall-clock time: it goes on while a script is suspended (Ctrl-Z). A holder continued alone
  (`kill -CONT <holder>`) after a Ctrl-Z in the start window still ends within its budget: the stop signals the run's
  first process, which has no group while stopped, by its number.
- Under `stty tostop`, Node tools (the web steps of `build.sh`, `lint.sh`, `test.sh`) are stopped by the terminal:
  Node sets every signal back to its default when it starts, TTOU included. With the terminal's default settings
  nothing is stopped.
- A stop is not a rollback: a script stopped while writing (`format.sh`, a build) leaves what it had written. A
  stop of `scripts/test.sh` during the scripts' tests leaves its report in `.cache/test/` and the scratch copies in
  `.cache/script-tests/` (probed with TERM and KILL: files only, no process).
- A signal that reaches the holder between the start of a run and the holder noting the run's number (two
  commands of `start_run`) finds no run to stop. An ending signal still ends the holder, and the watch stops the
  run within a second. A Ctrl-Z of the terminal there suspends the run with the holder while the run is still in
  the holder's group; a TSTP sent to the holder alone suspends the holder alone. Read from the code, not probed.
- A run that is never given a process group (a `timeout` that is not coreutils') keeps a stop waiting for the
  group for as long as the run lasts.
- The saved tests (`tests.md`) cover the stops and the refusals; the cases of this page and a holder killed in the
  middle of a stop or while suspended are probed, not saved.
- A script's own child killed outright (KILL) leaves what that child started; Chromium's crash handler, in a session
  of its own, leaves the group too (`../../web-ui/checks/browser-drivers/boundary.md`), as the colour probe's `ctxm` does
  (`extending.md`).
