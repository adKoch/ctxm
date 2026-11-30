---
covers: [scripts/audit.sh, scripts/update-advisories.sh, scripts/audit/**, scripts/lib/advisories*.sh]
reviewed: 2026-11-27
---
# Extending the dependency audit

How to add an ecosystem or a lock to `scripts/audit.sh` and what a change must keep; the refresh is in `refresh.md`, an
accepted advisory in `accepted-advisories/`; what the audit refuses and why is in `README.md`.

## Adding an ecosystem
npm is the worked example beside crates: `scan_npm`, `npmFindings`, `controls/npm.json`, `readNpmRecords`. Another
one needs, in this order:
1. its advisory data and tool, the owner's decision (`../../architecture/toolchain/shells.md`): an `advisories-*`
   input (`github:`, default branch) in `ADVISORY_INPUTS` (`update-advisories.sh`), and in the `audit` shell
   (`nix/named-shells.nix`) the data's variable and the tool's path (`CTXM_<TOOL> = lib.getExe …`), both in
   `AUDIT_SHELL_VARIABLES` (`scripts/lib/advisories.sh`); the tool's path pattern in `store_path_pattern` and its
   line in `default-shell-evaluate.sh`, so the default-shell check refuses a path outside the store;
2. `scan_<ecosystem>` in `scripts/lib/advisories-scan.sh`: `run_tool "$CTXM_<TOOL>"` with the tool's offline flags,
   its own empty configuration, JSON on stdout;
3. a reader in `findings.mjs` returning `vulnerable` and `warnings` lines, its row in `answer.mjs`'s `READERS`, and
   its cases in `scripts/audit/tests/` (a builder in `reports.mjs`, the refusals in `readers.test.mjs`), and a
   stand-in of the tool in `tests/standins/` that reads configuration where the tool does, named by its variable
   in `audit-run.mjs`, with its isolation case in `audit-isolation.test.mjs`;
4. the data's dates: a function reading one record's date in `advisory-dates.mjs`, its row in `describe-data.mjs`'s
   `READERS`, its line in `print_newest_dates` (`audit.sh`) and `print_counts` (`update-advisories.sh`), and the
   form of its records in `tests/advisory-data.mjs`;
5. a seeded lock in `controls/` with its row in the README there and in `AUDIT_CONTROLS`, then its
   `AUDITED_LOCKS` entry.

A second lock of a known ecosystem is one `AUDITED_LOCKS` entry; the list may then name it.

## What must not change
- The tool's exit code must be 0 with no finding or 1 with at least one (`answer.mjs`, and again in
  `count_agreed_findings`); every other case is no answer. `report.mjs` answers only with exit 0. A tool with other
  codes is mapped in its `scan_` function.
- Every text of a lock, an advisory or the list goes through `escapeField`, once; `audit.sh` prints no tool output.
- The controls run before the project's locks, without the list, and in the refresh before the new data is
  installed. A control whose advisory was withdrawn gets another long-known advisory; a control is never removed.
- `require_shell_of_this_lock` asks the flake, never the environment, for the data and the tools' paths; a tool is
  started by its path, never by name.
- The printed date is read from the data, never from the lock's record of a commit.
- `run_tool` and `ask_upstream_head` keep the empty environment, the empty home and a new folder of the run where
  the tools run.
- Failing on warnings (`--deny`) tightens the check: the owner's decision (Q-O5a: "Warn only"), not built.
- The refresh installs only the upstream's newest commits, moves only the advisory inputs and replaces `flake.lock`
  last, in one rename and only while it is the one read, so a failed, stopped or overtaken refresh changes nothing.
- Both scripts write only in a folder of the run under their own folder in `.cache/`, and `remove_stale_runs`
  (`scripts/lib/advisories.sh`) removes kept ones older than the longest budget, so none is removed while it runs.
- The question to the upstream keeps its isolation (`refresh.md`): the ceiling folder and the refusal of a path
  holding `:`, `GIT_CONFIG_NOSYSTEM`, HTTPS only, no redirects, no prompt, no proxy, no certificate store of the
  caller's.
- A new audit test file is named in `scripts/lib/script-tests.sh` (`../../testing/script-tests/README.md`).
