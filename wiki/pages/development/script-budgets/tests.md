---
covers: [scripts/lib/tests/budget-*.test.mjs, scripts/lib/tests/shell-entry.test.mjs, scripts/lib/tests/budgeted-script.mjs, scripts/lib/tests/terminal.mjs, scripts/lib/tests/processes.mjs, scripts/lib/tests/standins/**]
reviewed: 2026-11-29
---
# Tests of the script budgets

The saved tests of the time budgets and the shell entry, the break each one catches, and how a case is built; how any
script's test is added is in `../../testing/script-tests/README.md`.

| File in `scripts/lib/tests/` | Catches |
|---|---|
| `budget-stop.test.mjs` | a stop over the budget or on TERM that leaves a process, also one that ignores TERM; a changed stop line or exit code; a run started with INT ignored or the terminal's stops not ignored; a script's own 124 read as a stop |
| `budget-holder-kill.test.mjs` | a killed holder whose run goes on; TERMs repeated inside the run that put the watch's kill off |
| `budget-start.test.mjs` | a stop that comes before the run has its process group and is lost; a Ctrl-Z there that hangs the holder; a Ctrl-C there that the run outlives |
| `budget-terminal.test.mjs` | Ctrl-C, Ctrl-\ or Ctrl-Z that does not reach the run; a second Ctrl-C that ends the script before its run; a wrong `script` taken, or the flake's refused |
| `budget-refusals.test.mjs` | a budget inside a budget; a missing helper passed over, in `ensure_budget` and in `check.sh` |
| `shell-entry.test.mjs` | a shell entered without end; wrong advice for the default shell and for a mark set by hand |

## How a case is built
- `makeBudgetedScript(body)` (`budgeted-script.mjs`) writes `scripts/fake.sh` into a scratch copy: the entry lines of
  every script, then the body. The body writes its PIDs to `$MARKS/pids` and the file `$MARKS/ready`.
  `startScript` starts it; `writeStep` replaces a step of the copy's `check.sh` (`CHECK_STEPS`, read from its line
  `readonly STEPS=(...)`), `startCheck` starts that.
- `processesOfReadyRun` finds the holder, the run's group and every process started; `membersOfRun` and `leftAfter`
  say what is left, by PID and start time (`processes.mjs`). Each file has `afterEach(stopWhatIsLeft)`: it kills
  what a case noted (`rememberStarted`), and a noted group's members only while its leader is the same process.
- A stop by the holder is checked at the script's end: the run's group must be empty then. Waiting longer would let
  the watch hide a holder that stopped nothing.
- `startOnTerminal` (`terminal.mjs`) gives the script a terminal through `script`, under a shell with job control,
  as a user's shell is: without one the script's group is orphaned and the kernel drops Ctrl-Z. `press` types a key,
  `continueJob` is `fg`. `script` is `CTXM_SCRIPT`, refused unless it is
  `/nix/store/<hash>-util-linux-minimal-<version>-bin/bin/script`.
- `standins/timeout` starts the run of the script `LATE_RUN` names two seconds late, its PID in `$MARKS/late`;
  `standins/nix` is a shell that never says its name.
- The copy has a budget of its own, outside the group of `scripts/test.sh`, whose stop reaches the copy's holder.
- A script that has not ended after 20 s fails its case.

## Showing that a test catches its break
Copy `scripts/` to the task's folder, take the protecting line out of the copy, and run the test file by the copy's
form: `nix develop <worktree> --command <copy>/scripts/test.sh --script scripts/lib/tests/<file>` (a copy older than
the form: `../git-work/recipes.md`). The test must fail there and pass in the worktree. For a hole a change closes,
the copy is `scripts/` of the commit before it.

## Probed, not saved
A holder killed in the middle of a stop or while suspended; a holder that fails by itself at the budget's end;
`remove_stale_runs` with two runs removing the same folders (a race); a stop of `scripts/test.sh` while these tests
run; the wait after KILL (`stop-details.md`); the limits of `limits.md`.
