---
covers: [crates/cli/src/commands/draft/edit.rs, crates/core/src/draft/pinned.rs, crates/cli/src/commands/draft/value.rs, tests/e2e/tests/cli_draft_values.rs]
reviewed: 2026-12-13
---
# `ctxm draft` edits

The steps that change the draft; the command's other parts are in `README.md`. User-facing description:
`docs/cli.md` ("`ctxm draft`").

- `edit.rs`: `add`, `remove`, `add-file`, `remove-file`. Each reads the stored draft or, with none, `start_draft` at
  the library's `commit()` (so the library is opened for every edit), changes it, and stores it with
  `compose_draft` + `write_all`. The core's checks (`Draft::validate`) refuse a target inside `.ctxm/` or an unsafe
  path; `Draft::add_instance` refuses an instance already in the draft (`AlreadyListed`); `Draft::remove_instance`
  refuses an unlisted instance (`NotListed`) or an ambiguous bare name (`Ambiguous`, listing preset instances and `-p`).
  `add` reads `<template>[(p1,p2)][@<version>] [-p <preset>]... [--commit]` (`commands/named.rs`), pins and validates
  presets via `draft::pin_instance_for_draft` (`crates/core/src/draft/pinned.rs`), and records the instance with
  `Draft::add_instance`; an unknown, never-released or unreadable template/preset is refused before anything is written.
  `remove` parses `<template>[(p1,p2)] [-p <preset>]...` (`parse_instance_label`) and removes the instance with its pin.
  The printout names each canonical label on `  templates:` and `  pins:`, and porcelain emits `draft-pin` after
  `draft-value` (`porcelain/draft.rs`).
- `value.rs`: `set` and `remove` for `set-var` and `remove-var`: default to project-wide values, or scope to one
  instance when `--template <name>` (and optional `-p`/`--preset` or quoted `<name>(p1,p2)`) is given (`Draft::set_var`
  / `Draft::remove_var`), then `compose_draft` checks names. `remove` refuses when no value is held for that name (and
  instance, if scoped). `--var`'s parser (`cli::variable_value`) splits `NAME=VALUE` at the first `=`. Values print as
  `  values: a=1, b=2` (project-wide) and `  values (<label>): ...` (instance-scoped; quoted via `printed::values_shown`
  when ambiguous), and as `draft-value <name> <value> [<label>]` records after `draft-own` (`porcelain::draft_setup`).
