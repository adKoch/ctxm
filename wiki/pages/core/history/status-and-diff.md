---
covers: [crates/core/src/status/**, crates/cli/src/commands/status.rs, crates/cli/src/commands/diff.rs]
reviewed: 2026-10-11
---
# Status and local diff

Approved design (ADR-004, ADR-014 §2); built in TSK-030. Local edits are `diff(rendered, current)`
(`ctxm-folder/README.md`).

## Core (`crates/core/src/status/`, pure)
- `compare(files, managed)` reads the stored `rendered` copy first, then the file on disk, both through the
  `ProjectFiles` port (`project-files.md`). A `rendered` copy that is missing or unreadable is a `HistoryError`
  (`MissingCopy`, or `Project(...)` for a symlink in `.ctxm/`): a broken history is an error, never a state.
- The file on disk is `Current::Bytes`, `Missing`, or `Unreadable(ProjectError)`: a managed file that is a symlink
  (or a folder) is reported with the adapter's reason, never read through (`write-refusals.md`).
- `FileState` (`unchanged`, `modified`, `missing`, `unreadable`) compares bytes only. The executable bit is left out
  on purpose: an apply never strips an existing `x`, so a file that had one before the apply would look modified
  right after it, and a non-unix adapter reports none.
- `FileState::Conflicted` (TSK-039) comes from the lock's `conflicted` flag alone and wins over the disk state
  (unchanged, missing, even unreadable), so a conflict never shows as a mere edit; the `rendered` copy is still read,
  so a broken history stays an error. `ProjectStatus::conflicted_files()` counts them for exit code 2.
- `project_status(files)` is `None` without `.ctxm/ctxm.lock` (not managed), else the templates and one state per
  file in the lock's order. It reads every file before returning, so a broken history prints nothing else.
- `local_diff(comparison)` gives unified diff lines (`--- a/p`, `+++ b/p` or `/dev/null`, `@@` hunks from `diffy`,
  `\ No newline at end of file`); empty for unchanged or unreadable files; one `Binary files ... differ` line when
  either side is not UTF-8. Content goes through `library::escaped_keeping_lines`: lines split only at `\n`, every
  control (tab, `\r`) and invisible character becomes `\u{X}`, quotes and backslashes stay. Paths go through
  `escaped`. So a literal `\u{202e}` typed by the user prints the same as an escaped RLO.
- `ChangeSides { path, before, after }.diff()` (`status/change.rs`, TSK-047) diffs a planned change: `local_diff`
  with an absent side as `/dev/null` (a created file too, as `--- /dev/null`); nothing when both are absent. Every
  review's `d`, `ctxm diff --incoming` and the API's reviews use it.

## CLI (`commands/status.rs`, `commands/diff.rs`)
- The project is `ProjectDir::new(".")` after `-C` (`../../architecture/project-fs-adapter.md`). Neither command
  writes; history errors become `CliError::Failed` with the core's escaped message (exit 1).
- `status` prints `template <name> (commit <c>, source <s>)` (bold on a terminal) then `<state padded> <path>`, with
  `: <reason>` for unreadable files; it exits 0 even then, and 2 while any file is `conflicted`. Porcelain: `applied`
  and `file` records (`docs/cli.md`).
- Several templates (TSK-166): templates in the order added; each file line ends with ` (<its templates>)`, and
  the `file` record gives the file's other templates as trailing fields. One template prints 0.6's output.
- `diff` reads all comparisons before printing; `<file>` must be a path the lock lists, exactly. It prints the
  readable files' diffs, then fails naming every unreadable one. `--incoming` prints the diff of the update's
  plan instead (`../../cli/update-command.md`); `--local` and `--incoming` conflict in clap. Porcelain prints the
  same diff.
- `--original <file>` (TSK-036; clap requires the file, conflicts with the others) is `compare`'s comparison with
  the stored base (`read_base`) as the old side: the original against the disk, flag not shown. A file without base
  is refused with the core's `UnapplyError::NoOriginal` text (exit 1).

Clearing the flag: `resolve.md`.

Tests: `crates/core/src/status/tests.rs` and `diff/tests.rs` (over the shared `MemoryProject`,
`crate::history::tests::memory_files`); e2e `tests/e2e/tests/cli_status.rs`, `cli_diff.rs` and `cli_resolve.rs` build
their project with the shared `ctxm_e2e::managed_project::write_managed_project` (or `write_conflicted_project`;
`../../testing/e2e.md`), written before `apply` existed; `apply` then `status`: `cli_apply.rs`; two templates:
`cli_several_templates_status.rs`.
