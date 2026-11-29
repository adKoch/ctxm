---
covers: [crates/cli/src/commands/template/release.rs, crates/cli/src/commands/template/release/**, crates/cli/src/porcelain/release.rs, crates/cli/src/porcelain/mode.rs, tests/e2e/tests/cli_template_release*.rs]
reviewed: 2026-11-27
---
# Changing `ctxm template release`

How to add a field or a record to the release's output, and what a change to the command must keep.

## Adding a field or a record
- A new field goes last on its record and a new need is a new kind (`.claude/rules/cli.md` 4). A classifying field takes
  a fixed word from a `match` in `porcelain/`; the human line takes its words from the same value.
- Change `docs/cli.md`'s row and the expected records of `porcelain_gives_the_release_its_files_and_the_stored_release`.
- A new kind of reviewed file (a `TemplateFile` variant) needs an arm in `file_path`, `file_source`, the review's
  `file_line` and the core's `marks_of`; the compiler names each.

## What must not change
- A `--yes` identifier is compared before the review is printed (the `library` record may come first), and the review is
  printed before the question, so a closed pipe ends the command before it asks.
- After a `y` the plan is made again; nothing is stored when its identifier changed.
- The question defaults to No: only `y` or `yes` releases, and the end of the input is exit 3.
- Every created or modified file that can run code where an apply writes it is marked in the review, the records and the
  `d` diff, and `template.toml` carries the marks of every entry it adds or changes (`.claude/rules/network-security.md`
  10).
- Exit codes 0, 1 and 3 only; a new code is the owner's decision.
- Each refusal keeps its binary test (`.claude/rules/network-security.md` 13 and 14).
