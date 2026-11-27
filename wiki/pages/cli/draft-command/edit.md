---
covers: [crates/cli/src/commands/draft/edit.rs, crates/cli/src/commands/draft/value.rs, tests/e2e/tests/cli_draft_values.rs]
reviewed: 2026-11-27
---
# `ctxm draft` edits

The steps that change the draft; the command's other parts are in `README.md`. User-facing description:
`docs/cli.md` ("`ctxm draft`").

- `edit.rs`: `add`, `remove`, `add-file`, `remove-file`. Each reads the stored draft or, with none, `start_draft` at
  the library's `commit()` (so the library is opened for every edit), changes it, and stores it with
  `compose_draft` + `write_all`. The core's checks (`Draft::validate`) refuse a target inside `.ctxm/` or an unsafe
  path; the CLI adds only "already in the draft" / "not in the draft". `add` checks the template with `flatten`, so
  an unknown or broken template is refused with the library's own message before anything is written.
- `value.rs`: `set` and `remove` for `set-var` and `remove-var`: the stored draft (or one started as `edit.rs` does,
  through its `current` and `store`), the one value inserted or taken out, then `compose_draft`, whose
  `check_values` refuses a name no template could reach or a reserved one. Only `remove` adds a refusal (the draft
  holds no value for the name). `--var`'s parser (`cli::variable_value`) splits `NAME=VALUE` at the first `=`. No
  `--dry-run` or identifier, as for the other edits. The values print as `  values: a=1, b=2` (by name) after the
  setup lines (a value holding `, ` or `=`, empty, or with a space at either end is shown in double quotes, `printed::values_shown`, so the line is never ambiguous) and as `draft-value <name> <value>` records after `draft-own` (`porcelain::draft_setup`, so `draft
  show` and the apply review print them too).
