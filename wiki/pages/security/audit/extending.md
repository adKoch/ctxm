---
covers: [scripts/audit.sh, scripts/update-advisories.sh, scripts/audit/**, scripts/lib/advisories.sh]
reviewed: 2026-11-21
---
# Extending the dependency audit

How to add an ecosystem or a lock to `scripts/audit.sh`, how the refresh is built, and what a change must keep; what the audit refuses and why is in `README.md`.

## Adding an ecosystem
npm is the worked example beside crates: `scan_npm`, `npmFindings`, `controls/npm.json`. Another one needs, in this
order:
1. its advisory data: an `advisories-*` input (`github:`, default branch) and a tool in the `audit` shell with the
   shell's two variables, the owner's decision (`../../architecture/toolchain/shells.md`); then the input in `ADVISORY_INPUTS`
   (`update-advisories.sh`), the variables in `ADVISORY_VARIABLES` (`scripts/lib/advisories.sh`) and its count in
   `print_counts`;
2. `scan_<ecosystem>` in `audit.sh`: the tool's offline flags, its own empty configuration, JSON on stdout, run
   through `run_tool`;
3. a reader in `findings.mjs` returning `vulnerable` and `warnings` lines, its row in `answer.mjs`'s `READERS`, and
   its cases in `scripts/audit/tests/` (a builder in `reports.mjs`, the refusals in `readers.test.mjs`), and a
   stand-in of the tool in `tests/standins/` that reads configuration where the tool does, with its isolation case in
   `audit-isolation.test.mjs`;
4. a seeded lock in `controls/` with its row in the README there, its `require_control_found` line, then the
   `audit_lock` line.

A second lock of a known ecosystem is one `audit_lock` line.

## The refresh
`scripts/update-advisories.sh` runs in the default shell, so it works when the data pinned now can no longer be
fetched or built. It copies `flake.lock` into a folder of the run under `.cache/update-advisories/`
and bases everything on that copy (`--reference-lock-file`): the new lock (`--output-lock-file`), the audit shell built
from it (`print_flake_advisories`), the counts. Last, `replace_lock` refuses when `flake.lock` no longer equals the
copy, and renames the new lock from the run's folder over it (one file system, checked). `scripts/audit/zip-count.mjs`
counts the npm records from the archive's end record, or its zip64 end record past 65534: the default shell has no tool
that lists a zip. It does not run the audit's controls: the next audit does.

Nix answers from its cache when GitHub cannot be reached (a warning, exit 0). So `read_upstream_heads` first asks
each upstream for its newest commit (`ask_upstream_head`: `git ls-remote`, empty environment, outside any repository,
HTTPS only), and `require_upstream_heads` refuses a new lock not pinning those; `--option tarball-ttl 0` stops Nix
reusing its last hour's answer. Tests: `refresh-refusals.test.mjs`, `refresh-isolation.test.mjs`.

## What must not change
- The tool's exit code must be 0 with no finding or 1 with at least one (`answer.mjs`, and again in
  `count_agreed_findings`); every other case is no answer. `report.mjs` answers only with exit 0. A tool with other
  codes is mapped in its `scan_` function.
- Every text of a lock or an advisory goes through `escapeField`, once; `audit.sh` prints no tool output.
- The controls run before the project's locks. A control whose advisory was withdrawn gets another long-known
  advisory; a control is never removed.
- `require_shell_of_this_lock` asks the flake, never the environment.
- `run_tool` and `ask_upstream_head` keep the empty environment, the empty home and a new folder of the run where
  the tools run.
- An accepted advisory (an ignore list) and failing on warnings (`--deny`) loosen or tighten the check: each is the
  owner's decision, and neither is built.
- The refresh installs only the upstream's newest commits, moves only the advisory inputs and replaces `flake.lock`
  last, in one rename and only while it is the one read, so a failed, stopped or overtaken refresh changes nothing.
- Both scripts write only in a folder of the run under their own folder in `.cache/`, and `remove_stale_runs`
  (`scripts/lib/advisories.sh`) removes kept ones older than the longest budget, so none is removed while it runs.
