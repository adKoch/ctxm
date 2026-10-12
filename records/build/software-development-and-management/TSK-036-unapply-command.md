---
id: TSK-036
title: "`ctxm unapply`, with `--take-original` and the stored original shown"
status: working
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-036-unapply-command
depends_on: [TSK-042, TSK-044, TSK-016]
scope: [crates/core/src/unapply/** (the take-original request only), crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `unapply` and `diff` lines only), crates/cli/src/commands/unapply.rs, crates/cli/src/commands/unapply/**, crates/cli/src/commands/diff.rs (showing the stored original), crates/cli/src/commands/apply/** and crates/cli/src/commands/update/** (only to share the review, the question and the session, behaviour unchanged), crates/cli/src/registry.rs and crates/cli/src/registry/** (removing a project), crates/cli/src/porcelain.rs and crates/cli/src/porcelain/** (new record kinds or values only), tests/e2e/src/** (new fixtures), tests/e2e/tests/cli_unapply*.rs, tests/e2e/tests/cli_diff.rs, docs/cli.md, wiki/pages/cli/**, wiki/pages/core/history/plans/unapply-plan.md, crates/core/src/registry/** (removing a project), wiki/pages/core/history/registry.md, wiki/pages/core/history/update-and-unapply.md, wiki/pages/core/history/plans/original-flag.md, wiki/pages/core/history/status-and-diff.md, wiki/pages/testing/e2e.md]
wiki:
  - wiki/pages/cli/update-command.md   # the review, question and session shared with apply; how update uses them
  - wiki/pages/cli/output-and-exit-codes.md   # colours, --porcelain, escaping, exit codes to keep
  - wiki/pages/cli/registry-file.md   # the registry file: save, errors after the write; removing a project
  - wiki/pages/core/history/registry.md   # the model (no unregister yet)
  - wiki/pages/core/history/update-and-unapply.md   # the review step rules; unapply restore semantics
  - wiki/pages/cli/porcelain.md   # record kinds and fixed words for new kinds
  - wiki/pages/core/history/write-refusals.md   # what the adapter refuses; the executable flag on a restore
  - wiki/pages/core/history/ctxm-folder.md   # what .ctxm/ holds: the stored original and its copies
  - wiki/pages/core/history/resolve.md   # a conflicted file points to ctxm resolve
  - wiki/pages/architecture/project-fs-adapter.md   # the write, and the emptied .ctxm/ removed (TSK-044)
  - wiki/pages/testing/e2e.md   # the sandboxes for the new cli_unapply tests
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-008, ADR-014, ADR-016)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/cli/apply-command.md   # closest model: the flow, the review, question and session this command shares
- wiki/pages/core/history/plans/unapply-plan.md   # the plan: requests, refusals, kept reasons, identifier

[worker]
- wiki/pages/core/history/plans/original-flag.md   # the original's content and flag that --take-original gives back
- wiki/pages/core/history/status-and-diff.md   # ctxm diff and its format, for showing the stored original

[reviewer, tester]
- wiki/pages/testing/probes/cli-binary-probes.md   # running the binary isolated, one construct per case

## Goal
The user removes a template from a project with `ctxm unapply` (or one file with `ctxm unapply <file>`), reviewing it
exactly as an apply, and gets their original files back with their own edits kept; they can see a file's stored
original, and take it back as it was with `--take-original` (REQ-001 §6, ADR-004, ADR-014, ADR-016).

## Acceptance criteria
```gherkin
Scenario: unapply restores the originals
  Given a project with an existing CLAUDE.md, applied with a template that also created files, and a user edit in a
    part of CLAUDE.md the template did not touch
  When `ctxm unapply` runs and the user answers y
  Then CLAUDE.md is the original plus the user's edit, the created files are gone, the project has no `.ctxm/`, and
    the project is no longer in the registry

Scenario: the review step and the dry run work as for an apply
  Given a project to unapply with a file that can run code and a file that cannot be given back cleanly
  When `ctxm unapply` runs, or `ctxm unapply --dry-run` then `ctxm unapply --yes <identifier>`
  Then the same per-file review, code-running marks, question, identifier rules and exit codes as `ctxm apply`
    apply; kept files are listed with their reason and stay recoverable, and the summary says how to finish them

Scenario: one file at a time
  Given a project with three managed files
  When `ctxm unapply <file>` runs and the user answers y
  Then only that file is given back; the others stay managed and the project stays registered

Scenario: seeing and taking the stored original
  Given a managed file the user edited, whose original is stored
  When the user asks to see the original (`ctxm diff --original <file>` or the command the Submission names)
  Then it prints the stored original against the file on disk, in the `ctxm diff` format, and writes nothing;
    `ctxm unapply --take-original <file>` then writes that original back as it was (content and executable flag),
    discarding the user's edits to it after the review step, and the file leaves the history

Scenario: refusals
  Given a project with no history, a file the history does not list, a conflicted file, `--take-original` for a file
    ctxm created (no original), or `--take-original` without a file
  When `ctxm unapply` runs
  Then a named error says why (a conflicted file points to `ctxm resolve`), nothing is written, and the exit code is 1
```

## Constraints
- The plans, identifiers and kept reasons come from the core (`plan_unapply`, TSK-034, TSK-040, TSK-042); the write
  goes through `crates/project-fs` (TSK-044). `--take-original` is planned in the core like the other requests.
- Output, colours, `--porcelain`, `-C`, exit codes and escaping as built; the review, the question and the session
  are shared with `apply` and `update`, not copied.
- The project leaves the registry only when the template leaves its history; a failed registry update after the write
  is reported after the summary, as for an apply (TSK-043).
- Dependencies per ADR-012.
- From the TSK-042 review: the doc comment of `unapply::OriginalFlag::Recorded` ("a restore gives it back") is no
  longer always true now that a flag the user changed is kept.

## Out of scope
- Several templates per project; other formats' section restore.

## Testing notes
Run the binary on temporary projects, a temporary git library and a temporary home; answer through stdin; edit files
and flags between steps; check that nothing is written on every path that does not answer y, and that no `.ctxm/`
and no registry entry is left after a full unapply.

## Release notes
`ctxm unapply` gives your original files back, keeping your edits; `--take-original` takes a file's original as it was.

## Log
- 2026-10-12: written in full by the Leader (ADR-016; the adapter work split out as TSK-044). Milestone 3, wave 9,
  after TSK-042.
- 2026-10-12: librarian fcce9a9 set `wiki:` and Must read (flag: scope gaps). Leader: scope adds crates/core/src/registry/** (removing a project) and the wiki pages the command makes stale (core/history/registry.md, update-and-unapply.md, plans/original-flag.md, status-and-diff.md, testing/e2e.md). Starts after TSK-042 merges.
- 2026-10-12: TSK-042 merged; dispatched to worker (worktree), wave 9.
- 2026-10-12: submission 9e09923 on task/TSK-036-unapply-command (`ctxm diff --original <file>`;
  `UnapplyRequest::TakeOriginal`; apply/update/unapply share apply/session.rs; exit 0 with kept files; porcelain
  `kept`, `unapplied`). Worker's lines:
  Wiki: must-read wiki/pages/cli/apply-command.md — the steps after planning (--yes before printing, question, re-plan after y, write_all, registry saved after the write with the summary printed first) are what unapply shares; I moved them into apply/session.rs
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — held files (Keep Conflict/Deleted) stay in the history with their copies, and the template is dropped only for a Template request with no held file; this drives template_left, the registry removal and the summary
  Wiki: must-read wiki/pages/core/history/plans/original-flag.md — Release::Restore { exact_flag } is the only change that clears a bit; take-original sets exact_flag whenever the flag is recorded, so a user-changed flag goes back
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — local_diff's format and `compare` (rendered as the old side); diff --original reuses compare and swaps in the base
  Wiki: also used wiki/pages/cli/update-command.md, wiki/pages/cli/registry-file.md, wiki/pages/cli/porcelain.md, wiki/pages/testing/e2e.md, .claude/rules/clean-code.md (200-line and 3-argument limits)
  Wiki: created wiki/pages/cli/unapply-command.md
  Wiki: updated wiki/pages/cli/{README.md, apply-command.md, update-command.md, output-and-exit-codes.md, porcelain.md, registry-file.md}, wiki/pages/core/history/{registry.md, status-and-diff.md, update-and-unapply.md}, wiki/pages/core/history/plans/{unapply-plan.md, original-flag.md}, wiki/pages/testing/e2e.md
  Wiki: saved ~15 min (wiki/pages/cli/apply-command.md and update-command.md: the shared review and question layout told me where the session belonged)
- 2026-10-12: dispatched to reviewer, review round 1.
