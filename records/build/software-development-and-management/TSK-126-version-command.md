---
id: TSK-126
title: "CLI: `ctxm version` command"
status: completed
requirement: REQ-005
release: 0.5.1
milestone: 1
branch: task/TSK-126-version-command
depends_on: []
scope: [crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/**, crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, tests/e2e/tests/cli.rs, docs/cli.md, wiki/pages/cli/**]
wiki:
  - wiki/pages/cli/porcelain.md   # the output rules if the version line is printed through the shared output
  - wiki/pages/testing/probes/cli-binary-probes/README.md   # running the binary from an empty folder and temporary HOME
  - wiki/pages/cli/template-command.md   # a small command as built, if a model is needed
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-10 — "Let's also add help command"; asked what it should add: "Add `ctxm version`")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/cli/README.md   # crate layout, where a command is wired, the e2e sandbox
- wiki/pages/cli/output-and-exit-codes.md   # exit codes, refused arguments (exit 1), `--help`/`--version` exit 0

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
- 2026-11-10: librarian references set (531ee1f). Dispatched to the worker.
- 2026-11-10: submitted, commit a9e2cf6. Sent to the reviewer.
  Wiki: must-read wiki/pages/cli/README.md — a command goes in `cli.rs` (clap definition) plus one file in `commands/`, and the e2e tests use `ctxm_e2e::cli_sandbox` with a temporary HOME as the working folder
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — a command line clap cannot parse exits 1 and `--version` exits 0; output goes through `Output::line`, never `println!`
  Wiki: read wiki/pages/cli/README.md, wiki/pages/cli/output-and-exit-codes.md
  Wiki: updated wiki/pages/cli/README.md (lists the `version` command and how it gets its line; lists `cli.rs` among the e2e tests)
  Wiki: saved ~5 min (wiki/pages/cli/README.md)
- 2026-11-10: review round 1/3 PASS (2 non-blocking: wiki/pages/cli/README.md:19 line is 155 characters; tests/e2e/tests/cli.rs:16 still expects "ctxm 0.5.0", for TSK-127). Merged into main.
  Wiki: must-read wiki/pages/cli/README.md — a command is a clap variant in `cli.rs` plus one file in `commands/`; e2e tests use `ctxm_e2e::cli_sandbox` with a temporary HOME as the working folder (checked the new test does)
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — `--help`/`--version` exit 0, an unparsable command line exits 1, and output goes through `Output` rather than `println!` (which panics with exit 101 on a closed stdout)
  Wiki: read wiki/pages/cli/README.md, wiki/pages/cli/output-and-exit-codes.md
  Wiki: saved ~3 min (wiki/pages/cli/output-and-exit-codes.md)
