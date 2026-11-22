---
covers: [scripts/lib/budget.sh, scripts/lib/budget-signals.sh, scripts/lib/budget-run.sh, scripts/lib/common.sh, scripts/check.sh, scripts/install.sh, scripts/browser/**]
reviewed: 2026-11-22
---
# Limits of the script budgets

What the time budgets of `scripts/` do not cover, and where they behave in a way a reader might not expect.

- `install.sh` has no budget: outside the dev shell, `timeout` would come from the host.
- A stopped step's time includes ending what it had started, so it can be up to 5 s above the time allowed.
- After the holder is killed, the run goes on for up to a second, until the watch looks, and then gets the grace.
- `check.sh` measures the run's own budget with `SECONDS`, wall-clock time: a clock set back during a run gives it
  more time (bash has no monotonic clock; each step's clock is monotonic).
- The watch in the run times its grace with `SECONDS` too: a clock set forward during a stop cuts the watch's grace
  short (it only acts when the holder is gone), one set back lengthens it.
- A script in one of the flake's other shells stays in it while `CTXM_SHELL` names it: a shell entered before
  `flake.nix` or `flake.lock` changed is used as it is (leave it and enter again), and a `CTXM_SHELL` exported on the
  host is taken at its word.
- A stop that arrives while `budget-run.sh` forks the watch (TERM is ignored there for one fork) is not heard by
  the command: it runs until the holder's KILL at the end of the grace.
- The budget is wall-clock time: it goes on while a script is suspended (Ctrl-Z).
- Under `stty tostop`, Node tools (the web steps of `build.sh`, `lint.sh`, `test.sh`) are stopped by the terminal:
  Node sets every signal back to its default when it starts, TTOU included. With the terminal's default settings
  nothing is stopped.
- A stop is not a rollback: a script stopped while writing (`format.sh`, a build) leaves what it had written.
- The budget code has no saved tests (the audit and the browser check have: `../../testing/script-tests.md`). A change to `budget.sh` is probed with a scratch copy of `scripts/` whose steps
  are replaced by fakes, run as `nix develop <worktree> --command bash <copy>/scripts/check.sh` (`../wiki-pages.md`,
  Checking a copy of the wiki, is the same recipe).
- A script's own child killed outright (KILL) leaves what that child started; Chromium's crash handler, in a session
  of its own, leaves the group too (`../../web-ui/checks/browser-drivers/boundary.md`).
