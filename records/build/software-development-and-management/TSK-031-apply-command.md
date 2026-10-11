---
id: TSK-031
title: "`ctxm apply` with the review step"
status: proposed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-031-apply-command
depends_on: [TSK-014, TSK-030]
scope: [crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `apply` lines only), crates/cli/src/commands/apply.rs, crates/cli/src/commands/apply/**, crates/cli/src/porcelain.rs (new record kinds only), tests/e2e/tests/cli_apply*.rs, docs/cli.md, wiki/pages/cli/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-008, ADR-014; re-cut of TSK-014 by the Leader)
---
## Must read

## Goal
`ctxm apply <template> [--var k=v]` shows the user what will change — per file, with code-running changes marked —
asks before writing, and then writes the files and the history all or nothing (ADR-008, ADR-014 §3).

## Acceptance criteria
(Outline; written in full when TSK-014 and TSK-030 are merged.)
- The review summary and `Apply? [y/N/d=show diff]`, default No, exit 3 on No.
- `--dry-run` never writes and prints the plan identifier; `--yes` writes only the plan with that identifier.
- REQ-001 §6: applying a template of 3 fragments to a project with an existing CLAUDE.md merges by section and
  records history; `ctxm status` then shows every file unchanged.

## Log
- 2026-10-11: created by the Leader from the TSK-014 re-cut (outline). Milestone 3, wave 4.
