---
id: TSK-170
title: "CLI: ctxm apply writes a draft; the own layer shows as the project's own"
status: submitted
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-170-cli-apply-draft
depends_on: [TSK-161]
scope: [crates/cli/src/cli.rs, crates/cli/src/commands/apply.rs, crates/cli/src/commands/apply/**, crates/cli/src/commands/status.rs, crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, tests/e2e/tests/cli_apply_draft*.rs, tests/e2e/tests/cli_status.rs, docs/cli.md, wiki/pages/cli/apply-command/**, wiki/pages/cli/porcelain.md, wiki/pages/core/history/status-and-diff/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

## Goal
`ctxm apply` with no template name applies the project's draft with the review, `--dry-run` and `--yes` of every
apply, writes exactly what `ctxm draft show` showed, and refuses an identifier whose plan has changed; `ctxm status`
and the reviews name the own layer as the project's own (REQ-009 §2.6, §2a.2; TSK-167 review findings 3–4).

## Acceptance criteria
```gherkin
Scenario: a draft is applied
  Given an empty folder with a draft of [game-code, nix] and an own fragment for CLAUDE.md
  When the owner runs ctxm apply --dry-run, then ctxm apply --yes <id>
  Then the review lists every file with its change and code-running marks, the written files equal ctxm draft
    show --out's files, the draft is gone, and the lock lists game-code, nix and the own layer

Scenario: the plan changed since it was shown
  Given a draft shown with an identifier, then the library or a project file changed
  When the owner runs ctxm apply --yes <that identifier>
  Then it is refused, nothing is written, and the message says the plan changed (and that the library moved, when
    it did)

Scenario: no draft and no template
  Given a project with no draft
  When the owner runs ctxm apply with no template name
  Then it is refused, saying to name a template or make a draft, exit 1

Scenario: the own layer by name
  Given a project with game-code and an own part in CLAUDE.md
  When the owner runs ctxm status, and ctxm status --porcelain
  Then CLAUDE.md shows game-code and the project's own in words, and porcelain uses `.` as docs/cli.md describes

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and docs/cli.md describes ctxm apply of a draft
```

## Constraints
- `ctxm apply <template>` keeps its behaviour; a draft is applied only when no template is named.
- ADR-014: existing porcelain record kinds keep their fields; exit codes keep their meaning.
- The core's draft plan (TSK-167 `plan_draft`) is the only planning path.

## Out of scope
- The server and web UI (TSK-162, TSK-163); unapply wording for own files (TSK-169's area).

## Testing notes
- E2E tests on temporary projects and a test library: apply of a draft (dry run, yes), a stale identifier, no draft,
  status with the own layer.

## Release notes
- `ctxm apply` writes the project's draft after showing its review.

## Log
- 2026-11-18: goal written by the Leader; written in full after TSK-161 merged.
