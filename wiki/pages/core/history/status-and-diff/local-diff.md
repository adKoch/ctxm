---
covers: [crates/core/src/status/**, crates/cli/src/commands/diff.rs]
reviewed: 2026-11-29
---
# The local diff and `ctxm diff`

The diff lines the core makes from two sides of a file, and the command that prints them (ADR-004, ADR-014 §2; TSK-030).

## Core (`crates/core/src/status/`, pure)
- `local_diff(comparison)` gives unified diff lines (`--- a/p`, `+++ b/p` or `/dev/null`, `@@` hunks from `diffy`,
  `\ No newline at end of file`); empty for unchanged or unreadable files; one `Binary files ... differ` line when
  either side is not UTF-8. Content goes through `library::escaped_keeping_lines`: lines split only at `\n`, every
  control (tab, `\r`) and invisible character becomes `\u{X}`, quotes and backslashes stay. Paths go through
  `escaped`. So a literal `\u{202e}` typed by the user prints the same as an escaped RLO.
- `ChangeSides { path, before, after }.diff()` (`status/change.rs`, TSK-047) diffs a planned change: `local_diff`
  with an absent side as `/dev/null` (a created file too, as `--- /dev/null`); nothing when both are absent. Every
  review's `d`, `ctxm diff --incoming` and the API's reviews use it.

## CLI (`commands/diff.rs`)
- `diff` reads all comparisons before printing; `<file>` must be a path the lock lists, exactly. It prints the
  readable files' diffs, then fails naming every unreadable one. `--incoming` prints the diff of the update's
  plan instead (`../../../cli/update-command/README.md`); `--local` and `--incoming` conflict in clap.
  Porcelain prints the
  same diff.
- `--original <file>` (TSK-036; clap requires the file, conflicts with the others) is `compare`'s comparison with
  the stored base (`read_base`) as the old side: the original against the disk, flag not shown. A file without base
  is refused with the core's `UnapplyError::NoOriginal` text (exit 1).

Tests: `crates/core/src/status/diff/tests.rs`; e2e `tests/e2e/tests/cli_diff.rs` (project setup: `README.md`).
