---
covers: [scripts/**/tests/**, scripts/test.sh, scripts/lib/script-tests.sh, scripts/browser-check.sh]
reviewed: 2026-11-30
---
# Tests of the scripts

Where the saved tests of `scripts/` live and how a test file is named; adding one is in `adding.md`.

## Where
- Every test of `scripts/` is `scripts/<part>/tests/*.test.mjs`, on `node --test`, run by `scripts/test.sh` (the
  minimal tier): a Node module is tested directly, a bash script through a scratch copy of `scripts/`. Most checks of
  a script stay probes; a test is saved for a break that can be named.
- `scripts/audit/tests/`: the audit's escaping, readers, agreement rule, accepted list, advisory dates and zip files;
  `audit.sh` and `update-advisories.sh` end to end, refusals and isolation; the audit's tools are named by variables,
  and the refresh gets no caller `PATH` (`refresh-tools.mjs` links only its own tools, so a host `cargo-audit` is not
  found by name; the audit tests' `PATH` is `AUDIT_RUN_TOOLS` plus the stand-ins, so a tool the audit starts by name is
  added to that list) (`../../security/audit/README.md`).
- `scripts/browser/tests/`: the browser check's guards, its start with doubles and its stops; no browser starts
  (`../../web-ui/checks/browser-drivers/boundary.md`).
- `scripts/lib/tests/`: the time budgets and the shell entry (`../../development/script-budgets/tests.md`), the
  default-shell check's judging functions (`../../architecture/toolchain/default-shell-check.md`),
  `check-hidden-characters.sh` (`../../development/scripts/when-to-run.md`), `write-code-point.sh` (`docs/scripts.md`),
  the refusals of `scripts/test.sh` and `scripts/browser-check.sh` over the test files, `test.sh`'s focused forms
  (`../../development/scripts/focused-tests.md`), and the wiki check (`wiki-check.test.mjs` on the scratch wiki
  `wiki-copy.mjs`: `../../development/wiki-pages/checks.md`).
- Git-ignored scratch in a checked place exists only in the main checkout, so a run in a worktree cannot show it;
  `check-hidden-characters.sh` reads it, tracked or not, except `agents/<role>/tmp-task/`.

## Naming
- `scripts/lib/script-tests.sh` names every test file. `scripts/test.sh` and `scripts/browser-check.sh` refuse to
  start when a named file is missing, a `*.test.mjs` is not named there or a folder cannot be read, and fail, naming
  the files, when a file holds no test or Node's report ends before its plan line (`require_tests_as_named`,
  `require_tests_in_each_file`).
- A test names the break it would show, as `catches: <the break>`: the older tests as a comment above the test, the
  newer ones (`advisory-dates.test.mjs`) as the start of the test's name. Follow the file you add to.
