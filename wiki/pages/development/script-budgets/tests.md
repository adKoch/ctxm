---
covers: [scripts/lib/tests/budget-*.test.mjs, scripts/lib/tests/shell-entry.test.mjs, scripts/lib/tests/budgeted-script.mjs, scripts/lib/tests/terminal.mjs, scripts/lib/tests/processes.mjs, scripts/lib/tests/standins/**]
reviewed: 2026-11-22
---
# Tests of the script budgets

The saved tests of the time budgets and the shell entry, the break each one catches, and how a case is built; how any script's test is added is in `../../testing/script-tests.md`.

| File in `scripts/lib/tests/` | Catches |
|---|---|
| `budget-stop.test.mjs` | a stop over the budget or on TERM that leaves a process, also one that ignores TERM; a changed stop line or exit code; a run that starts with INT ignored; a script's own 124 read as a stop |
| `budget-holder-kill.test.mjs` | a killed holder whose run goes on; TERMs repeated inside the run that put the watch's kill off |
| `budget-start.test.mjs` | a stop that comes before the run has its process group and is lost |
| `budget-terminal.test.mjs` | Ctrl-C, Ctrl-\ or Ctrl-Z on a terminal that does not reach the run; a `script` that is not the flake's |
| `budget-refusals.test.mjs` | a budget inside a budget; a missing helper passed over, in `ensure_budget` and in `check.sh` |
| `shell-entry.test.mjs` | a shell entered without end; wrong advice for the default shell and for a mark set by hand |

## How a case is built
- `makeBudgetedScript(body)` (`budgeted-script.mjs`) writes `scripts/fake.sh` into a scratch copy: the entry lines of
  every script, then the body. The body writes its PIDs to `$MARKS/pids` and the file `$MARKS/ready`.
  `startScript` starts it; `writeStep` replaces a step of the copy's `check.sh`, `startCheck` starts that.
- `processesOfReadyRun` finds the holder, the run's group and every process started; `membersOfRun` and `leftAfter`
  say what is left. Each case ends with nothing left, checked by PID and start time (`processes.mjs`), and each file
  has `afterEach(stopWhatIsLeft)`, so a failed case leaves nothing either.
- A stop by the holder is checked at the script's end: the run's group must be empty then. Waiting longer would let
  the watch hide a holder that stopped nothing.
- `startOnTerminal` (`terminal.mjs`) gives the script a terminal through `script`, under a shell with job control,
  as a user's shell is: without one the script's group is orphaned and the kernel drops Ctrl-Z. `press` types a key,
  `continueJob` is `fg`. `script` is `CTXM_SCRIPT`, refused unless it is
  `/nix/store/<hash>-util-linux-minimal-<version>-bin/bin/script`.
- `standins/timeout` starts one run two seconds late; `standins/nix` is a shell that never says its name.
- The copy takes a budget of its own (the test's `CTXM_WITHIN_BUDGET` is not passed on), so its run is outside the
  group of `scripts/test.sh`. A stop of `test.sh` reaches the copy's holder, which stops its run.
- A script that has not ended after 20 s fails its case (`ended` gives "not ended").

## Showing that a test catches its break
Copy `scripts/` to the task's folder, take the protecting line out of the copy, and run the test file there:
`nix develop <worktree> --command node --test scripts/lib/tests/<file>` from the copy's root. The test must fail
there and pass in the worktree. For a hole a change closes, the copy is `scripts/` of the commit before it.

## Probed, not saved
A holder killed in the middle of a stop or while suspended; a holder that fails by itself at the budget's end;
`remove_stale_runs` with two runs removing the same folders; the limits of `limits.md`.
