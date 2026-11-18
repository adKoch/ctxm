---
id: TSK-161
title: "CLI: ctxm draft — add, remove, add-file, remove-file, show and drop"
status: submitted
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-161-cli-draft
depends_on: [TSK-160, TSK-167]
scope: [crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/draft.rs, crates/cli/src/commands/draft/**, crates/cli/src/porcelain/draft*.rs, crates/cli/src/porcelain.rs, tests/e2e/tests/cli_draft*.rs, docs/cli.md, wiki/pages/cli/draft-command/**, wiki/pages/cli/README.md, wiki/pages/cli/porcelain.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

## Goal
From the command line the owner, and an agent, can make a draft in a project and read its result before anything is
written: add and remove templates and own files, see the list of resulting files and each file with every part
marked by where it comes from (plain text and porcelain), write the result to a folder, and drop the draft
(REQ-009 §2.3–2.5, §2a.1–2a.3, §2a.7).

## Acceptance criteria
```gherkin
Scenario: a draft for a new project
  Given an empty folder
  When the owner runs ctxm draft add game-code, ctxm draft add nix, and ctxm draft add-file project.md --target
    CLAUDE.md
  Then ctxm draft show lists every resulting file, and nothing outside .ctxm/ was written

Scenario: one file with its marks, for people and for agents
  Given that draft
  When the owner runs ctxm draft show CLAUDE.md, and an agent runs ctxm draft show CLAUDE.md --porcelain
  Then each part is marked with its template or as the project's own, in plain words and in porcelain lines that
    docs/cli.md describes

Scenario: the result in a folder
  When the owner runs ctxm draft show --out <dir>
  Then <dir> holds every resulting file as the preview has it, and the project is unchanged

Scenario: removing and dropping
  When the owner runs ctxm draft remove nix, ctxm draft remove-file CLAUDE.md, and ctxm draft drop
  Then each changes the draft as named, and after drop no draft is left in .ctxm/

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and docs/cli.md describes ctxm draft
```

## Constraints
- A draft starts from the project's applied templates, values and own layer (TSK-160 `start_draft`).
- ADR-014 conventions: subcommands, `--porcelain` record kinds new and documented, exit codes keep their meaning.
- The own layer is named for people as the project's own (not as `.`).
- `--out` never writes inside the project; an existing non-empty folder is refused.

## Out of scope
- Applying a draft with `ctxm apply` and showing the own layer in status (TSK-170); the server and web UI.

## Testing notes
- E2E tests on temporary projects and a test library: new folder draft, show (plain and porcelain), --out, remove,
  drop, and refusals (unknown template, a target inside .ctxm/).

## Release notes
- `ctxm draft` makes a draft of a project's setup and shows the result before anything is written.

## Log
- 2026-11-18: written by the Leader; split from the first TSK-161 (draft commands here, apply and own-layer display in
  TSK-170).
