---
covers: [scripts/audit.sh, scripts/update-advisories.sh, scripts/audit/**, scripts/lib/advisories*.sh, flake.lock]
reviewed: 2026-11-27
---
# The dependency audit

How `scripts/audit.sh` decides that a locked dependency has a known vulnerability and why it cannot pass without an answer; its output and the refresh are in `docs/scripts.md` (The dependency audit).

| Item | What it covers |
|---|---|
| `boundary.md` | What comes from outside and how each abuse case is answered |
| `refresh.md` | How the refresh of the advisory data is built, in which order, and why it asks the upstream first |
| `accepted-advisories/` | The accepted-advisory list: its format, judging an entry, adding one |
| `extending.md` | Adding an ecosystem or a lock, and what a change must keep |

- **Rule (REQ-012 requirement 1; `.claude/rules/network-security.md` rule 12):** a crate or npm package in the locks
  with a known vulnerability fails the audit, named with its version and the advisory.
- **Rule (owner, 2026-11-20, D1 in `ctxm/discussions/2026-11-20-migration-and-0-8.md`):** the audit is offline and
  not a step of `scripts/check.sh`; only `scripts/update-advisories.sh` fetches advisory data; there is no age limit,
  the audit prints the data's date.
- **Rule (owner, 2026-11-22, Q-O5c/d "you decide"; main's reading in the same file):** the printed date is the
  newest advisory's own in each database, read from the data the locked hash covers; no minimum record count.
- **Rule (owner, 2026-11-22, Q-O5a "Warn only"):** advisories that name no vulnerability are printed as warnings and
  never fail the audit.

## The boundary
The table of abuse cases and their answers is `boundary.md`; the shell check `require_shell_of_this_lock` compares the
data and the tools' paths with what the flake gives (`../../architecture/toolchain/shells.md`). A refusal is exit 1
with one `error:` line; tool output stays in the run's folder. Saved tests are in `scripts/audit/tests/`
(`../../testing/script-tests.md`).

## Parts, in reading order
- `scripts/audit.sh`: its header, then `main`: the order (shell check, the list's check, the dates, the controls,
  the two locks) and the effects.
- `scripts/lib/advisories.sh`: `AUDIT_SHELL_VARIABLES` and `print_audit_shell_values`, the flake's values for the
  data and the tools, shared with the refresh.
- `scripts/lib/advisories-scan.sh`: the scanning half both scripts share: `run_tool` starts a tool by its path,
  `scan_lock`, `write_control_findings` and `require_report_read`, `count_agreed_findings`, the controls
  (`require_controls_found`). `audit.sh` reads a project lock with the list (`write_lock_findings`).
- `scripts/audit/findings.mjs`: pure. One reader per tool turns its JSON report into lines; `escapeField` is the only
  escaping, in the form of the CLI's (`../../cli/output-and-exit-codes/escaping.md`).
- `scripts/audit/answer.mjs`: pure, the agreement rule; the answer is the last line. `report.mjs` is the edge: exit 0
  answered, any other exit (Node's own failures too) no answer.
- `scripts/audit/accepted.mjs`: pure, the list's reading and `splitAccepted`; `check-accepted.mjs` is its edge
  before the audit (exit 2 for a list it cannot use; any other exit is its own failure, never blamed on the list),
  `report.mjs` while a report is read (`accepted-advisories/judging.md`).
- `scripts/audit/advisory-dates.mjs`: pure, the newest usable date; `describe-data.mjs` is its edge: it reads the
  RustSec tree, the npm archive (`zip-files.mjs`, `zip-count.mjs`) and the clock.
- `scripts/audit/controls/`: seeded locks with one long-known advisory each, named so no tool takes them for project
  locks.

## What it does not see
- Yanked crates: that check asks crates.io.
- A vulnerability with no advisory in the pinned data, and data that lost advisories other than the controls': the
  refresh's counts show that.
- When the data was read upstream: the date is the newest record the data holds, so a source that stopped
  publishing looks as old as its last record.
- `node` is the first on `PATH`, the audit shell's own; only the two tools are started by path.
