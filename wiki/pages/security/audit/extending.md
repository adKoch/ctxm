---
covers: [scripts/audit.sh, scripts/update-advisories.sh, scripts/audit/**, scripts/lib/advisories.sh]
reviewed: 2026-11-21
---
# Extending the dependency audit

How to add an ecosystem or a lock to `scripts/audit.sh`, how the refresh is built, and what a change must keep; what the audit refuses and why is in `README.md`.

## Adding an ecosystem
npm is the worked example beside crates: `scan_npm`, `npmFindings`, `controls/npm.json`. Another one needs, in this
order:
1. its advisory data: an `advisories-*` input and a tool in the `audit` shell with the shell's two variables, the
   owner's decision (`../../architecture/toolchain/shells.md`); then the input in `ADVISORY_INPUTS`
   (`update-advisories.sh`), the variables in `ADVISORY_VARIABLES` (`scripts/lib/advisories.sh`) and its count in
   `print_counts`;
2. `scan_<ecosystem>` in `audit.sh`: the tool's offline flags, its own empty configuration, JSON on stdout, run
   through `run_tool`;
3. a reader in `findings.mjs` returning `vulnerable` and `warnings` lines, and its row in `report.mjs`'s `READERS`;
4. a seeded lock in `controls/` with its row in the README there, its `require_control_found` line, then the
   `audit_lock` line.

A second lock of a known ecosystem is one `audit_lock` line.

## The refresh
`scripts/update-advisories.sh` runs in the default shell, so it works when the data pinned now can no longer be
fetched or built. It writes the new lock with `--output-lock-file` to `.cache/update-advisories/`, builds the audit
shell from it with `--reference-lock-file` (`print_flake_advisories`), counts, and copies the lock over `flake.lock`
last. `scripts/audit/zip-records.mjs` counts the npm records from the archive's end record: the shell has no tool
that lists a zip. It does not run the audit's controls: the next audit does.

## What must not change
- The tool's exit code and `report.mjs`'s must both be 0 or both be 1; every other pair is no answer. A tool with
  other codes is mapped in its `scan_` function.
- Every text of a lock or an advisory goes through `shown`, once; `audit.sh` prints no tool output.
- The controls run before the project's locks. A control whose advisory was withdrawn gets another long-known
  advisory; a control is never removed.
- `require_shell_of_this_lock` asks the flake, never the environment.
- `run_tool` keeps the empty environment, the empty home and the work folder as the place the tools run in.
- An accepted advisory (an ignore list) and failing on warnings (`--deny`) loosen or tighten the check: each is the
  owner's decision, and neither is built.
- The refresh moves only the advisory inputs and replaces `flake.lock` last, so a failed or stopped refresh changes
  nothing.
- Both scripts write only in their own folder under `.cache/`.
