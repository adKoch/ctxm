---
id: TSK-170
title: "CLI: ctxm apply writes a draft; the own layer shows as the project's own"
status: completed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-170-cli-apply-draft
depends_on: [TSK-161]
scope: [crates/cli/src/cli.rs, crates/cli/src/commands/apply.rs, crates/cli/src/commands/apply/**, crates/cli/src/commands/status.rs, crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, tests/e2e/tests/cli_apply_draft*.rs, tests/e2e/tests/cli_status.rs, docs/cli.md, wiki/pages/cli/apply-command/**, wiki/pages/cli/porcelain.md, wiki/pages/core/history/status-and-diff/**]
wiki:
  - wiki/pages/cli/apply-command/review.md   # the review's marks and words, the question and the `d` diff that the draft review reuses
  - wiki/pages/cli/porcelain.md   # record kinds and the `.` own-layer field (ADR-014: existing kinds keep their fields)
  - wiki/pages/core/history/ctxm-folder/own-layer.md   # what .ctxm/own.toml holds and how the lock names the own layer
  - wiki/pages/core/history/ctxm-folder/draft-preview.md   # what `draft show` showed, which apply must write byte for byte
  - wiki/pages/core/history/plans/apply-identifier.md   # how the plan identifier is made and compared
  - wiki/pages/core/history/update-and-unapply.md   # review step rules shared by every apply
  - wiki/pages/testing/e2e.md   # e2e sandbox and test conventions
  - wiki/pages/cli/output-and-exit-codes.md   # exit 1 for refusals, exit codes keep their meaning
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/cli/draft-command/README.md   # closest model: the finished `ctxm draft show` (preview, words for the own layer, `printed::OWN`, e2e on ApplySandbox)
- wiki/pages/core/history/ctxm-folder/draft-apply.md   # `plan_draft`, `DraftPlan` (id, marks, library_changed): the only planning path
- wiki/pages/cli/apply-command/README.md   # the flow a draft apply joins (identifier check, session, write, registration)

[worker, reviewer]
- wiki/pages/core/history/status-and-diff/README.md   # `ctxm status` rows the own layer must show by name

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
- 2026-11-18: references set by the librarian. Dispatched to worker (wave 10; TSK-169 in review in parallel).
- 2026-11-19: the session restarted mid-task; uncommitted work found intact in the worktree; worker resumed. Leader: keep the draft-apply.md edit to the CLI side (TSK-171 owns that page).
- 2026-11-19: submission 28ee1e22. Leader accepts the one-sentence CLI pointer in ctxm-folder/draft-apply.md. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/cli/draft-command/README.md — the own layer is "the project's own" for people (`printed::OWN`) and `.` only in porcelain; `draft show` plans with source `local` and `apply::project_builtins`, which I reused so the identifiers match
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-apply.md — `plan_draft` returns `DraftPlan` with `plan()`/`library_changed()`, and the caller writes `plan().write_plan()`; it is the only planning path
  Wiki: must-read wiki/pages/cli/apply-command/README.md — steps 3, 6 and 7 (identifier check, plan made again after `y`, write) are `apply/session.rs` and shared, so the draft flow reuses `Confirmation` and `session::write`
  Wiki: must-read wiki/pages/core/history/status-and-diff/README.md — status shows ` (<its templates>)` only with several templates; I extended that rule to projects with the own layer
  Wiki: read wiki/pages/cli/apply-command/review.md, wiki/pages/cli/porcelain.md, wiki/pages/core/history/ctxm-folder/own-layer.md, wiki/pages/core/history/ctxm-folder/draft-preview.md, wiki/pages/testing/e2e.md, wiki/pages/cli/output-and-exit-codes.md
  Wiki: created wiki/pages/cli/apply-command/draft.md
  Wiki: updated wiki/pages/cli/apply-command/README.md, wiki/pages/cli/porcelain.md, wiki/pages/core/history/status-and-diff/README.md, wiki/pages/core/history/ctxm-folder/draft-apply.md (one sentence, CLI pointer only)
  Wiki: missing — TSK-167's review findings 3–4, which the Goal cites, are not written down anywhere I could find; I worked from the Goal's wording
  Wiki: saved ~20 min (draft-command/README.md, apply-command/README.md) | cost ~10 min (TSK-167 review findings 3–4)
  Proposed: records/build/software-development-and-management/proposed/own-layer-word-shared.md
- 2026-11-19: review round 1 PASS (non-blocking: "the library moved" note compares with the draft's own commit, not the commit shown; no e2e test of the registry after a draft apply, and its `gone` logic repeats unapply's; a reviewed date). Merged b74ce88e; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/cli/draft-command/README.md — the own layer is "the project's own" for people (`printed::OWN`) and `.` only in porcelain; `draft show` plans with source `local` and `project_builtins`. I checked that `drafted::Planner` builds the same request, so the identifiers match.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-apply.md — the write plan also stores the own layer and removes the draft (`compose_draft_removal`), so the CLI needs no step of its own for "the draft is gone"; `library_changed()` compares against the draft's commit (finding 1).
  Wiki: must-read wiki/pages/cli/apply-command/README.md — after a `y` the plan is made again and compared; `--yes` skips this because it just compared. The draft flow keeps that through `Confirmation`, after its own `check_named_plan`.
  Wiki: must-read wiki/pages/core/history/status-and-diff/README.md — status shows ` (<its templates>)` only with several templates, and one template prints 0.6's output; the change extends this only when the own layer writes a file.
  Wiki: read wiki/pages/core/history/ctxm-folder/draft-apply.md, docs/cli.md, .claude/rules/clean-code.md, records/discover/business-analysis/REQ-009-several-templates-and-drafts.md (§2a.2, §2a.7, §4)
  Wiki: missing — TSK-167's review findings 3–4 (the Goal cites them) are not written in any wiki page; the Leader's dispatch message gave their wording
  Wiki: saved ~10 min (draft-apply.md: draft removal is in the core write plan) | cost ~5 min (whether `printed::OWN` was reachable from status.rs)
