---
id: TSK-036
title: "`ctxm unapply`, with `--take-original` and the stored original shown"
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-036-unapply-command
depends_on: [TSK-042, TSK-044, TSK-016]
scope: [crates/core/src/unapply/** (the take-original request; dropping a template whose last file is released), crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `unapply` and `diff` lines only), crates/cli/src/commands/unapply.rs, crates/cli/src/commands/unapply/**, crates/cli/src/commands/diff.rs (showing the stored original), crates/cli/src/commands/apply/** and crates/cli/src/commands/update/** (only to share the review, the question and the session, behaviour unchanged), crates/cli/src/registry.rs and crates/cli/src/registry/** (removing a project), crates/cli/src/porcelain.rs and crates/cli/src/porcelain/** (new record kinds or values only), tests/e2e/src/** (new fixtures), tests/e2e/tests/cli_unapply*.rs, tests/e2e/tests/cli_diff.rs, docs/cli.md, wiki/pages/cli/**, wiki/pages/core/history/plans/unapply-plan.md, crates/core/src/registry/** (removing a project), wiki/pages/core/history/registry.md, wiki/pages/core/history/update-and-unapply.md, wiki/pages/core/history/plans/original-flag.md, wiki/pages/core/history/status-and-diff.md, wiki/pages/testing/e2e.md]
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
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-10-12: review round 1: CHANGES REQUESTED (blocking: following the summary's "To finish" hint (take-original or
  single-file unapply of the last held file) leaves the template in the lock with no files, the project registered,
  and a later update plans the whole template again; non-blocking: `run` is 28 lines; two long doc lines; a
  "every file" wording in diff --original; the apply's question wording). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/apply-command.md — steps 3, 6 and 7 (the `--yes` check before printing, the re-plan after `y`, write_all) are now `apply/session.rs`; I checked that apply and update keep their messages word for word (the `LIBRARY_INPUTS` text) and that unapply goes through it
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — held files (`Keep(Conflict|Deleted)`) stay in the history and only a `Template` request drops the template; this is the source of finding 1 (single-file requests never drop it)
  Wiki: must-read wiki/pages/testing/probes/cli-binary-probes.md — isolate each run with `env -i HOME=<temp>`, feed answers on stdin (`echo n |`, `</dev/null`), and the "changed while the question waited" probe `( sleep 0.5; edit; echo y ) |`
  Wiki: also used .claude/rules/clean-code.md, wiki/pages/cli/unapply-command.md, wiki/pages/cli/registry-file.md, wiki/pages/cli/porcelain.md, wiki/pages/core/history/plans/original-flag.md
  Wiki: missing — what the history and registry are left as when single-file requests release a template's last file, and that `ctxm update` then plans the template again (I noted this in agents/reviewer/unapply-probe-empty-template.md)
  Wiki: saved ~10 min (wiki/pages/testing/probes/cli-binary-probes.md: stdin answers and the changed-while-asked probe)
- 2026-10-12: Leader decision on finding 1 (within REQ-001 §6 and the Goal): when a request releases a template's
  last managed file, the template leaves the history and the project leaves the registry, whatever the request kind
  (this changes TSK-034's "a File request never drops the template" for that case only). Scope extended to
  crates/core/src/unapply/** for it. Back to the worker, review round 2/3.
- 2026-10-12: round 2 submission 28100dd (a template with no file left after a release leaves the history; `run`
  ~15 lines; long lines wrapped; single-file `diff --original` message). Worker's lines:
  Wiki: must-read wiki/pages/cli/apply-command.md — the registry is saved after the write and the summary is printed first; unapply keeps this when a single-file request now unregisters
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — a held file keeps its template listed; the new rule drops a template only when no file of it is left, so held originals stay recoverable
  Wiki: must-read wiki/pages/core/history/plans/original-flag.md — take-original keeps exact_flag; unchanged in this round
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — `check_all_readable`'s wording is for many files, so `--original` now has its own single-file message
  Wiki: updated wiki/pages/core/history/plans/unapply-plan.md (History after: the Leader's TSK-036 round-2 decision), wiki/pages/core/history/update-and-unapply.md, wiki/pages/cli/unapply-command.md, wiki/pages/cli/registry-file.md
  Wiki: saved ~5 min (wiki/pages/core/history/plans/unapply-plan.md: it pointed straight at unapply/remaining.rs)
- 2026-10-12: dispatched to reviewer, review round 2.
- 2026-10-12: review round 2: PASS (hand probes of finding 1 all correct; nit: three long prose lines). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/apply-command.md — the registry is saved after the write and the summary is printed first; I checked that this still holds when a single-file request now unregisters (probe 3)
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — a held file keeps its template listed; the new "History after" rule still holds that (probe 1, first step)
  Wiki: must-read wiki/pages/testing/probes/cli-binary-probes.md — isolated `env -i HOME=<temp>` runs with answers on stdin, and a snapshot compared before and after each refused run
  Wiki: also used wiki/pages/cli/registry-file.md, wiki/pages/cli/unapply-command.md, agents/reviewer/unapply-probe-empty-template.md (my round-1 note)
  Wiki: saved ~10 min (agents/reviewer/unapply-probe-empty-template.md: the probe setup and the steps to reproduce)
