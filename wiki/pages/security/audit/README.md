---
covers: [scripts/audit.sh, scripts/update-advisories.sh, scripts/audit/**, scripts/lib/advisories.sh, flake.lock]
reviewed: 2026-11-22
---
# The dependency audit

How `scripts/audit.sh` decides that a locked dependency has a known vulnerability and why it cannot pass without an answer; its output and the refresh are in `docs/scripts.md` (The dependency audit).

| Item | What it covers |
|---|---|
| `boundary.md` | What comes from outside and how each abuse case is answered |
| `refresh.md` | How the refresh of the advisory data is built and why it asks the upstream first |
| `extending.md` | Adding an ecosystem or a lock, and what a change must keep |

- **Rule (REQ-012 requirement 1; `.claude/rules/network-security.md` rule 12):** a crate or npm package in the locks
  with a known vulnerability fails the audit, named with its version and the advisory.
- **Rule (owner, 2026-11-20, D1 in `ctxm/discussions/2026-11-20-migration-and-0-8.md`):** the audit is offline and
  not a step of `scripts/check.sh`; only `scripts/update-advisories.sh` fetches advisory data; there is no age limit,
  the audit prints the data's day.

## The boundary
The table of abuse cases and their answers is `boundary.md`; the shell check `require_shell_of_this_lock` compares the
data with `flake.lock` (`../../architecture/toolchain/shells.md`). A refusal is exit 1 with one `error:` line; tool
output stays in the run's folder. Saved tests are in `scripts/audit/tests/` (`../../testing/script-tests.md`).

## Parts, in reading order
- `scripts/audit.sh`: its header, then `main`: the order (shell check, controls, the two locks) and the effects.
- `scripts/audit/findings.mjs`: pure. One reader per tool turns its JSON report into lines; `escapeField` is the only
  escaping, in the form of the CLI's (`../../cli/output-and-exit-codes/escaping.md`).
- `scripts/audit/answer.mjs`: pure, the agreement rule; the answer is the last line. `report.mjs` is the edge: exit 0
  answered, any other exit (Node's own failures too) no answer.
- `scripts/audit/controls/`: seeded locks with one long-known advisory each, named so no tool takes them for project
  locks.
- `scripts/lib/advisories.sh`: `print_flake_advisories`, the flake's values for the data, shared with the refresh
  (`scripts/update-advisories.sh`; `refresh.md`).

## What it does not see
- Yanked crates: that check asks crates.io.
- Advisories that name no vulnerability (`unsound`, `unmaintained`, `notice`) are printed as warnings and do not
  fail it.
- A vulnerability with no advisory in the pinned data, and data that lost advisories other than the controls': the
  refresh's counts show that.
- The day is the one `flake.lock` records; the hash does not cover it.
- Whether the tools are the flake's: it compares the data only (`boundary.md`).
