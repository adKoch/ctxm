---
id: TSK-083
title: "CLI: ctxm template new and ctxm template add"
status: submitted
requirement: REQ-004
release: 0.4
milestone: 1
branch: task/TSK-083-template-cli
depends_on: [TSK-081, TSK-082]
scope: [crates/cli/src/commands/template*, crates/cli/src/commands.rs, crates/cli/src/cli.rs, crates/cli/src/output.rs, crates/cli/src/porcelain/**, crates/cli/src/exit/**, docs/cli.md, tests/e2e/tests/cli_template*.rs, tests/e2e/release/scenarios.sh, wiki/pages/cli/**]
wiki:
  - wiki/pages/cli/apply-review.md   # how apply words the code marks and their reasons
  - wiki/pages/core/storing-authored-templates.md   # the store the commands call: commit, refusals
  - wiki/pages/core/library/editing-descriptions.md   # the sibling write; the Stale/refusal shape
  - wiki/pages/cli/library-and-config.md   # finding the library
  - wiki/pages/testing/probes/cli-binary-probes.md   # probes of the packaged binary
  - wiki/pages/development/scripts.md   # check.sh and the release scenarios
  - wiki/pages/cli/README.md   # the area's overview and where a new command page goes
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/cli/apply-command.md   # closest model: a command as built, and how CAN RUN CODE is shown
- wiki/pages/cli/output-and-exit-codes.md   # output, exit codes and refusal wording every command follows (ADR-014)
- wiki/pages/cli/porcelain.md   # the stable tab-separated lines the new commands add to
- wiki/pages/core/authoring.md   # the planner the commands call: AuthorRequest, AuthorPlan, refusals, code marks

### [tester]
- wiki/pages/testing/e2e.md   # how CLI e2e tests and the release scenarios are run

## Goal
From a terminal I can create a template from scratch and add a file to it from a path I name: `ctxm template new
<name> [--description …]` and `ctxm template add <name> <file> --target … --merge-type … [--render] [--as <path>]`.
Each step is one library commit, and a file that can run code is shown as such (REQ-004 §3.1; ADR-019 §4–5).

## Acceptance criteria
```gherkin
Scenario: create a template and add a file
  Given a library and a local file CLAUDE.md
  When I run ctxm template new notes --description "Notes" and ctxm template add notes CLAUDE.md --target CLAUDE.md --merge-type markdown-merge
  Then each prints what it stored and makes one library commit, and ctxm templates, ctxm show notes and ctxm apply notes work with it

Scenario: code is marked
  Given a file added with a target such as .claude/settings.json, .mcp.json, .envrc or an executable script
  When I run ctxm template add
  Then the output marks it CAN RUN CODE with the reason, as apply does

Scenario: refusals
  Given a taken or malformed name, a missing or unreadable file, a target inside .git, an unknown merge type, a template that is not local, or a library that moved
  When I run the command
  Then it exits 1 with the reason and the library is unchanged

Scenario: scripts can use it
  Given --porcelain
  When I run either command
  Then it prints stable tab-separated lines documented in docs/cli.md

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and the existing commands behave as before
```

## Constraints
- ADR-014 (CLI design: output, exit codes, porcelain). The CLI reads only the file named (ADR-019 §5).

## Out of scope
- Editing or removing an entry from the CLI; the web UI.

## Testing notes
- CLI e2e tests on a temporary library; the release scenarios script on the packaged binary.

## Release notes
- New: `ctxm template new` and `ctxm template add` create a template from scratch.

## Log
- 2026-11-01: written by the Leader from REQ-004 and the v0.4 plan (approved by the owner, 2026-11-01: "approved").
  Librarian references before dispatch.
- 2026-11-01: librarian batch d62a6ec set `wiki:` and Must read. Flags: no editor model page until TSK-085 (recheck TSK-086/087 Must read after it merges); web-ui/screens/ is full (10 items).
- 2026-11-02: dispatched to worker (worktree), milestone 1 wave 3 (TSK-081, TSK-082 merged).
- 2026-11-02: librarian batch 3a9a02e rechecked references (authoring.md and storing-authored-templates.md).
