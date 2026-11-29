---
covers: [crates/cli/src/commands/draft/edit.rs, crates/core/src/draft/pinned.rs, crates/cli/src/commands/draft/value.rs, tests/e2e/tests/cli_draft_values.rs]
reviewed: 2026-11-29
---
# `ctxm draft` edits

The steps that change the draft; the command's other parts are in `README.md`. User-facing description:
`docs/cli.md` ("`ctxm draft`").

- `edit.rs`: `add`, `remove`, `add-file`, `remove-file`. Each reads the stored draft or, with none, `start_draft` at
  the library's `commit()` (so the library is opened for every edit), changes it, and stores it with
  `compose_draft` + `write_all`. The core's checks (`Draft::validate`) refuse a target inside `.ctxm/` or an unsafe
  path, and `Draft::add_template` a template already in the draft (`AlreadyListed`); `Draft::remove_template` one it
  does not list (`NotListed`, "template `x` is not in the draft"); the CLI only prints the core's refusal. `add` reads
  `<template>[@<version>] [--commit]` (`commands/named.rs`), has the core choose the pin (`draft::pin_for_draft`, in
  `crates/core/src/draft/pinned.rs`: `choose_pin`, then the template flattened at that pin: `flatten_at` for a version,
  `flatten_listed` from the commit), and sets the pin with `Draft::add_template` (`remove_template` takes it out
  again); an unknown, never-released or unreadable template is refused before anything is written, through
  `Named::refused` as `apply` refuses it. `remove` also takes the template's pin out. The printout names each pin on a
  `  pins:` line, and porcelain has `draft-pin` records after `draft-value` (`porcelain/draft.rs`).
- `value.rs`: `set` and `remove` for `set-var` and `remove-var`: the stored draft (or one started as `edit.rs` does,
  through its `current` and `store`), the one value inserted or taken out, then `compose_draft`, whose `check_values`
  refuses a name no template could reach or a reserved one. Only `remove` adds a refusal (the draft holds no value for
  the name). `--var`'s parser (`cli::variable_value`) splits `NAME=VALUE` at the first `=`. No `--dry-run` or
  identifier, as for the other edits. The values print as `  values: a=1, b=2` (by name) after the setup lines (a value
  holding `, ` or `=`, empty, or with a space at either end is shown in double quotes, `printed::values_shown`, so the
  line is never ambiguous) and as `draft-value <name> <value>` records after `draft-own` (`porcelain::draft_setup`, so
  `draft show` and the apply review print them too).
