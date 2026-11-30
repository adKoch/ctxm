---
covers: [scripts/**/tests/**, scripts/test.sh, scripts/lib/script-tests.sh, scripts/browser-check.sh]
reviewed: 2026-11-29
---
# Tests of the scripts

Where the saved tests of `scripts/` live, how a new one is named and added, and what `node --test` does with its
arguments.

## Where
- Every test of `scripts/` is `scripts/<part>/tests/*.test.mjs`, on `node --test`, run by `scripts/test.sh` (the
  minimal tier): a Node module is tested directly, a bash script through a scratch copy of `scripts/`. Most checks of
  a script stay probes; a test is saved for a break that can be named.
- `scripts/audit/tests/`: the audit's escaping, readers, agreement rule, accepted list, advisory dates and zip files;
  `audit.sh` and `update-advisories.sh` end to end, refusals and isolation; the audit's tools are named by variables,
  and the refresh gets no caller `PATH` (`refresh-tools.mjs` links only its own tools, so a host `cargo-audit` is not
  found by name; the audit tests' `PATH` is `AUDIT_RUN_TOOLS` plus the stand-ins, so a tool the audit starts by name is
  added to that list) (`../security/audit/README.md`).
- `scripts/browser/tests/`: the browser check's guards, its start with doubles and its stops; no browser starts
  (`../web-ui/checks/browser-drivers/boundary.md`).
- `scripts/lib/tests/`: the time budgets and the shell entry (`../development/script-budgets/tests.md`), the
  default-shell check's judging functions (`../architecture/toolchain/default-shell-check.md`),
  `check-hidden-characters.sh` (`../development/scripts/when-to-run.md`), `write-code-point.sh` (`docs/scripts.md`),
  the refusals of `scripts/test.sh` and `scripts/browser-check.sh` over the test files, and `test.sh`'s focused forms
  (`../development/scripts/focused-tests.md`).
- Git-ignored scratch in a checked place exists only in the main checkout, so a run in a worktree cannot show it;
  `check-hidden-characters.sh` reads it, tracked or not, except `agents/<role>/tmp-task/`.

## Naming
- `scripts/lib/script-tests.sh` names every test file. `scripts/test.sh` and `scripts/browser-check.sh` refuse to
  start when a named file is missing, a `*.test.mjs` is not named there or a folder cannot be read, and fail, naming
  the files, when a file holds no test or Node's report ends before its plan line (`require_tests_as_named`,
  `require_tests_in_each_file`).
- A test starts with `catches:`, the break it would show.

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
   (`../development/script-budgets/tests.md`).

What must not change:
- A test changes only its scratch copy and stops only what it started, by PID.
- No test branch goes into a script; a tool a test needs comes from the dev shell, by the path its variable gives.
- No case waits without a limit.

## `node --test` (Node 24)
- Its arguments are globs, so a name that matches nothing passes with 0 tests, and a file with no tests counts as
  one passing test; the scripts read the TAP report for such a file.
- One file: `scripts/test.sh --script <name>` refuses a name the list lacks and reads the report.
