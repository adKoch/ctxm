---
covers: [scripts/lib/tests/scratch.mjs, scripts/lib/tests/budgeted-script.mjs, scripts/lib/tests/shell-entry.test.mjs, scripts/lib/tests/write-code-point.test.mjs, scripts/test.sh]
reviewed: 2026-11-30
---
# Adding a test of a script

How a test of a bash script is added, what it must keep, and what `node --test` does with its arguments.

## Adding a test of a bash script
`scripts/lib/tests/shell-entry.test.mjs` is the short example, `budget-stop.test.mjs` the one with processes.
1. Add `scripts/<part>/tests/<what>.test.mjs` and its name in `scripts/lib/script-tests.sh`.
2. Make the copy: `copyScripts(name)` (`scripts/lib/tests/scratch.mjs`) copies `scripts/` under
   `.cache/script-tests/`, removed after the file's tests. Its test files are stand-ins, so a run of the copy's
   `test.sh` never starts the real tests again.
3. Run the copy's script with `scriptEnvironment(root, more)`: the caller's `PATH`, a home beside the copy, nothing
   else. The case adds the shell's mark (`CTXM_DEVSHELL=1`, `CTXM_SHELL` and the copy's `CTXM_FLAKE_HASH`,
   `scratch.mjs`), and `CTXM_WITHIN_BUDGET=1` unless the budget is what it tests.
4. Replace what the script would start, never the script: a stand-in tool first on `PATH` (a `standins/` folder),
   or a step of the copy written by the case. What ran is read from marks the stand-ins leave.
5. Assert the exit code, the whole `error:` line and that nothing was started or written.
6. A case that starts processes uses `budgeted-script.mjs` and ends with none left.
7. Show in the submission that the test fails on the code without its protection
   (`../../development/script-budgets/tests.md`).
8. A refusal that prints a path runs in a UTF-8 locale (`LC_ALL=C.UTF-8`, as `write-code-point.test.mjs` does): an
   agent's shell is in one, and bash's `%q` prints a bidirectional control raw there, so a run in the `C` locale
   passes where the real one fails.

What must not change:
- A test changes only its scratch copy and stops only what it started, by PID.
- No test branch goes into a script; a tool a test needs comes from the dev shell, by the path its variable gives.
- No case waits without a limit.

## `node --test` (Node 24)
- Its arguments are globs, so a name that matches nothing passes with 0 tests, and a file with no tests counts as
  one passing test; the scripts read the TAP report for such a file.
- One file: `scripts/test.sh --script <name>` refuses a name the list lacks and reads the report; never call
  `node --test` by hand (`../../development/scripts/focused-tests.md`).
