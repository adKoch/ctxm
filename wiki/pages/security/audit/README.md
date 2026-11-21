---
covers: [scripts/audit.sh, scripts/audit/**, scripts/lib/advisories.sh, flake.lock]
reviewed: 2026-11-21
---
# The dependency audit

How `scripts/audit.sh` decides that a locked dependency has a known vulnerability and why it cannot pass without an answer; its output and the refresh are in `docs/scripts.md` (The dependency audit).

| Item | What it covers |
|---|---|
| `extending.md` | Adding an ecosystem or a lock, the refresh's parts, and what a change must keep |

- **Rule (REQ-012 requirement 1; `.claude/rules/network-security.md` rule 12):** a crate or npm package in the locks
  with a known vulnerability fails the audit, named with its version and the advisory.
- **Rule (owner, 2026-11-20, D1 in `ctxm/discussions/2026-11-20-migration-and-0-8.md`):** the audit is offline and
  not a step of `scripts/check.sh`; only `scripts/update-advisories.sh` fetches advisory data; there is no age limit,
  the audit prints the data's day.

## The boundary
Advisory records (two remote repositories) and the two locks come from outside. The script and the hashes in
`flake.lock` decide (`../../architecture/toolchain/shells.md`).

| Abuse case | Answer | Where |
|---|---|---|
| Data other than `flake.lock` pins: a shell entered before a refresh, variables set by hand | refused | `require_shell_of_this_lock` asks the flake, offline |
| Missing, empty or cut data | refused | the controls, `require_control_found` |
| A tool that failed, an unreadable report, a lock that is missing or lists no package, an exit code and a report that disagree | refused | `write_findings`, `findings.mjs` |
| A configuration that ignores an advisory | not read; a report naming one is refused | `prepare_work_dir`, `run_tool`, `crateFindings` |
| Control sequences or line breaks in advisory text | escaped, cut at 200 characters | `shown` in `findings.mjs` |
| A fetch | never: `--no-fetch`, `--offline`, the yanked check off | `scan_crates`, `scan_npm` |

A refusal is exit 1 with one `error:` line; the tools' own output goes to `.cache/audit/`, never to the terminal.
The cases are probed, not saved as tests: the scripts' Node modules have no test layer
(`../../testing/tests-and-tags.md`). The controls are the part that runs at every audit.

## Parts, in reading order
- `scripts/audit.sh`: its header, then `main`: the order (shell check, controls, the two locks) and the effects.
- `scripts/audit/findings.mjs`: pure. One reader per tool turns its JSON report into lines; `shown` is the only
  escaping, in the form of the CLI's (`../../cli/output-and-exit-codes/escaping.md`). `report.mjs` is its edge:
  exit 0 nothing known, 1 vulnerable, 2 no answer.
- `scripts/audit/controls/`: seeded locks with one long-known advisory each, named so that no tool takes them for
  the project's locks.
- `scripts/lib/advisories.sh`: `print_flake_advisories`, the flake's values for the data, shared with the refresh
  (`scripts/update-advisories.sh`; `extending.md`).

## What it does not see
- Yanked crates: that check asks crates.io.
- Advisories that name no vulnerability (`unsound`, `unmaintained`, `notice`) are printed as warnings and do not
  fail it.
- A vulnerability with no advisory in the pinned data, and data that lost advisories other than the controls': the
  refresh prints the counts for that.
- The day is the one `flake.lock` records; the hash does not cover it.
