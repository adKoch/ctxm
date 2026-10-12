---
id:
title: "The no-home error does not mention XDG_DATA_HOME, which `apply` and `update --all` now need"
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-016]
scope: [crates/cli/src/error.rs, docs/cli.md, wiki/pages/cli/library-and-config.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-016 worker]
approved_by:
---
## Goal
Since TSK-016, `ctxm apply` and `ctxm update --all` read the registry at `$XDG_DATA_HOME/ctxm/registry.toml` (or
`~/.local/share/...`). With no HOME and no absolute `XDG_DATA_HOME` they fail with `CliError::NoHomeDirectory`, whose
message says "set HOME, or CTXM_LIBRARY and XDG_CONFIG_HOME": following it still fails for those two commands. The
message should name what a user must set for the command that failed.

## Acceptance criteria
```gherkin
Scenario: apply without a home directory
  Given no HOME, CTXM_LIBRARY and XDG_CONFIG_HOME set, and no XDG_DATA_HOME
  When `ctxm apply <template>` runs
  Then the error names XDG_DATA_HOME (or HOME) as what to set, and nothing is written
```

## Constraints
- Other commands keep a message that is right for them.

## Out of scope
- Where the registry lives.

## Testing notes
Run the binary with `env -i CTXM_LIBRARY=... XDG_CONFIG_HOME=...`.

## Release notes
none (message wording).
