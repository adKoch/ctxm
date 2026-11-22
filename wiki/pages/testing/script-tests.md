---
covers: [scripts/**/tests/**, scripts/test.sh, scripts/lib/script-tests.sh, scripts/browser-check.sh]
reviewed: 2026-11-22
---
# Tests of the scripts

Where the saved tests of `scripts/` live, how a new one is named, and what `node --test` does with its arguments.

## Where
- A test of a script's Node module is `scripts/<part>/tests/*.test.mjs`, beside the module, run by `scripts/test.sh`
  (the minimal tier). Bash steps are probed, not saved, unless a boundary rule protects them.
- `scripts/audit/tests/`: the audit's escaping, readers, agreement rule and zip count; `audit.sh` and
  `update-advisories.sh` end to end, refusals and isolation, in a scratch copy under `.cache/script-tests/` with the
  stand-in tools of `standins/` first on `PATH` (`../security/audit/README.md`).
- `scripts/browser/tests/`: the browser check's guards, its start with doubles and its stops; no browser starts
  (`../web-ui/checks/browser-drivers/boundary.md`).
- `scripts/lib/tests/`: the refusal of a missing test file.

## Naming
- `scripts/lib/script-tests.sh` names every test file; a new file is added there. `scripts/browser-check.sh` refuses to
  start when a named guard file is missing. `scripts/test.sh` runs every `*.test.mjs` it finds and does not yet compare
  them with the list.
- A guard's test starts with `catches:`, the break it would show; the worker roles write it, and
  `scripts/browser/tests/guards.test.mjs` carries one.

## `node --test` (Node 24)
- Its arguments are globs, so a name that matches nothing passes with 0 tests, and a file with no tests counts as
  one passing test (`scripts/test.sh` has the same exposure).
- A probe that runs one test names the file and reads the TAP lines, not the exit code alone.
