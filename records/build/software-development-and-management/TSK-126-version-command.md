---
id: TSK-126
title: "CLI: `ctxm version` command"
status: submitted
requirement: REQ-005
release: 0.5.1
milestone: 1
branch: task/TSK-126-version-command
depends_on: []
scope: [crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/**, crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, tests/e2e/tests/cli.rs, docs/cli.md, wiki/pages/cli/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-10 — "Let's also add help command"; asked what it should add: "Add `ctxm version`")
---
## Must read

## Goal
`ctxm version` prints the same as `ctxm --version`, so the version can be asked for like any other command, and it
is listed in `ctxm help`.

## Acceptance criteria
```gherkin
Scenario: the version command
  When I run ctxm version
  Then it prints exactly what ctxm --version prints and exits 0

Scenario: it is listed
  When I run ctxm help (or ctxm --help)
  Then version is in the list of commands with a one-line description, and ctxm help version shows its usage

Scenario: it needs nothing
  Given no library, no config and a folder that is not a ctxm project
  When I run ctxm version
  Then it prints the version, exits 0 and writes nothing

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- `--version` / `-V` keep working as before.
- `ctxm version` takes no arguments; anything after it is refused as for other commands (exit 1).

## Out of scope
- More output than `--version` gives (build info, library version).

## Testing notes
- Run the binary from an empty temporary folder with a temporary HOME; compare with `--version`.

## Release notes
- `ctxm version` prints the version, as `ctxm --version` does.

## Log
- 2026-11-10: the owner: "Let's also add help command"; `ctxm help` exists, so I asked what it should add: "Add `ctxm version`".
