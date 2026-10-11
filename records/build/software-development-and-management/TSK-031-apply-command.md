---
id: TSK-031
title: "`ctxm apply` with the review step"
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-031-apply-command
depends_on: [TSK-014, TSK-030]
scope: [crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `apply` lines only), crates/cli/src/commands/apply.rs, crates/cli/src/commands/apply/**, crates/cli/src/environment.rs (reading the answer only), crates/cli/src/porcelain.rs (new record kinds only), tests/e2e/tests/cli_apply*.rs, docs/cli.md (text shared with TSK-033), wiki/pages/cli/**, wiki/pages/core/history/apply-plan.md]
wiki:
  - wiki/pages/cli/library-and-config.md   # finding the library and the project; the pin the plan is made at
  - wiki/pages/security/README.md   # which changes are code-running and are marked
  - wiki/pages/core/history/project-files.md   # the plan written all or nothing
  - wiki/pages/core/history/write-refusals.md   # what a write refuses and how it rolls back
  - wiki/pages/architecture/project-fs-adapter.md   # `ProjectDir` after `-C`
  - wiki/pages/core/history/ctxm-folder.md   # what `.ctxm/` holds after an apply (status lists files unchanged)
  - wiki/pages/testing/e2e.md   # tester: temporary projects and libraries
  - wiki/pages/testing/probes/apply-plan-probes.md   # reviewer: absent and present targets, skipped fragments
  - wiki/pages/testing/probes/project-write-probes.md   # reviewer, tester: injected write failures
  - wiki/pages/testing/probing-refusals.md   # reviewer, tester: one refused construct per case
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-008, ADR-014; re-cut of TSK-014 by the Leader)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/output-and-exit-codes.md   # closest model: porcelain, escaping, exit codes 2 and 3 start here
- wiki/pages/core/history/apply-plan.md   # what `plan_apply` returns: files, marks, warnings, identifier
- wiki/pages/core/history/update-and-unapply.md   # the review step: summary, `Apply? [y/N/d]`, `--yes` identifier

[worker]
- wiki/pages/core/history/status-and-diff.md   # closest command: reads the project, the diff the `d` answer shows

[reviewer, tester]
- wiki/pages/testing/probes/cli-binary-probes.md   # terminal and pipe probes of the binary

## Goal
`ctxm apply <template> [--var k=v]` shows the user what will change — per file, with the changes that can run code
marked — asks before writing, and then writes the files and the history all or nothing, so nothing reaches a project
unreviewed (ADR-008, ADR-014 §3, REQ-001 §6).

## Acceptance criteria
```gherkin
Scenario: a template of three fragments meets an existing CLAUDE.md
  Given a library template of 3 fragments and a project with an existing CLAUDE.md
  When `ctxm apply <template>` runs and the user answers y
  Then CLAUDE.md is merged by section, the other files are written, `.ctxm/` records the apply at the library's
    current commit, and `ctxm status` then lists every managed file as unchanged

Scenario: the review step comes before any write
  Given a template with an executable script and a `.claude/settings.json`
  When `ctxm apply <template>` runs
  Then before asking it prints, per file, the path, the merge type, what changes, and a prominent mark on each change
    that can run code, says how many such changes there are, and asks `Apply? [y/N/d=show diff]`; d shows the diff
    and asks again; Enter, n, any other answer or end of input write nothing and exit 3

Scenario: a dry run, then exactly that plan
  Given `ctxm apply <template> --dry-run` printed a plan and its identifier
  When `ctxm apply <template> --yes <identifier>` runs
  Then it writes without asking if the plan is still the same, and refuses with exit 1 and nothing written if anything
    changed (library, project files or values); `--dry-run` itself never writes

Scenario: an apply that cannot or should not go ahead
  Given a project where this template is already applied, or another template is, or a variable value is invalid
  When `ctxm apply` runs
  Then a named error says why (an applied template points to `ctxm update`), nothing is written, and the exit code is 1

Scenario: nothing would be managed
  Given a template whose every fragment would leave its file unchanged
  When `ctxm apply` runs
  Then the review says no file will be managed and that the template will still be recorded, before asking
```

## Constraints
- The plan, its identifier, warnings and code-running marks come from the core (`plan_apply`, TSK-014); the write
  goes through `crates/project-fs` (TSK-028). The CLI decides nothing about content.
- Output, colours, `--porcelain`, `-C`, exit codes and escaping as built (TSK-027, TSK-029, TSK-030); the diff the
  `d` answer shows uses the same format as `ctxm diff`.
- The question is always asked unless `--yes <identifier>` matches (ADR-014 §3); default No.
- Dependencies per ADR-012.

## Out of scope
- `update`, `resolve`, `unapply` (TSK-015); several templates per project (refused in 0.1, Leader decision).

## Testing notes
Run the binary on temporary projects and a temporary library; answer the question through stdin (y, n, d then y,
empty input); change a library file or a project file between a dry run and `--yes`; check that nothing is written
on every path that does not answer y.

## Release notes
`ctxm apply` shows what a template will change, marks anything that can run code, and asks before writing.

## Log
- 2026-10-11: created by the Leader from the TSK-014 re-cut (outline). Milestone 3, wave 4.
- 2026-10-11: written in full by the Leader after TSK-014 and TSK-030 merged. Wave 4, in parallel with TSK-033.
- 2026-10-11: librarian batch 06eb527 set `wiki:` and Must read. Dispatched to worker (worktree), wave 4 in parallel.
- 2026-10-11: submission 2b1cd2d on task/TSK-031-apply-command. Leader: the re-plan after `y` (a file edited while
  the question waits is never overwritten unseen; exit 1) is accepted — it serves REQ-001 P1. Worker's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — write through `Output::line` (never println!), escape template text once with `escaped`; exit 3 = aborted by the user
  Wiki: must-read wiki/pages/core/history/apply-plan.md — `ChangeKind::Skip` files are not managed; when none is managed the lock still names the template, and the command should say so
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — the review prints path, merge type, change, EXECUTABLE/code-running marks and the count, then asks `Apply? [y/N/d=show diff]`, always, default No
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — `local_diff(Comparison)` gives the `ctxm diff` format (a/ b/, /dev/null, escaped content), reused for the `d` answer
  Wiki: also used wiki/pages/cli/library-and-config.md, wiki/pages/security/README.md, wiki/pages/core/library/storage-and-pins.md (source `local`, `GitLibrary::commit`)
  Wiki: created wiki/pages/cli/apply-command.md
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/cli/output-and-exit-codes.md, wiki/pages/core/history/apply-plan.md, wiki/pages/core/history/status-and-diff.md
  Wiki: saved ~15 min (apply-plan.md: the PlannedFile fields and Skip semantics, without reading the core code first)
  Wiki: cost ~5 min (what the pin's `source` value should be for the local library: only an example in lock.rs and the sections line in storage-and-pins.md)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: PASS (non-blocking: one sentence in core/history/status-and-diff.md outside scope —
  Leader: accepted, the text is correct; `nothing_managed` could use the core's history; porcelain `warning` carries
  the core's English sentence; empty files and x-bit-only changes show no diff after `d`, documented). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — writing through `Output::line` (never println!) makes a closed pipe end with exit 1 and no panic; probed with `| head -1` and `>/dev/full`
  Wiki: must-read wiki/pages/core/history/apply-plan.md — Skip targets are not managed, yet the lock still names the template; checked that the review says so and that a second apply is `AlreadyApplied`
  Wiki: must-read wiki/pages/core/history/update-and-unapply.md — the review prints path, merge type, change, EXECUTABLE and code-running marks plus the count, then asks `Apply? [y/N/d=show diff]` with default No; checked on a terminal and through a pipe
  Wiki: must-read wiki/pages/testing/probes/cli-binary-probes.md — isolate each run with `env -i HOME=<temp>`, and use `script -qec ... | cat -v` to see the colour codes on a terminal
  Wiki: read wiki/pages/cli/apply-command.md (new), wiki/pages/security/README.md (by way of code.rs)
  Wiki: missing the probe pages do not say that the agent's Bash leaves stdin open, so a command that asks waits until the timeout (saved to agents/reviewer/interactive-probe-stdin.md)
  Wiki: cost ~3 min (a probe run without a stdin redirect waited until the timeout)
- 2026-10-11: merge into main conflicts in wiki/pages/core/history/status-and-diff.md (TSK-033 rewrote the same test
  line). Back to the worker to bring main in.
- 2026-10-11: the worker merged main (d069978), resolving status-and-diff.md by keeping main's text plus the accepted sentence; minimal tier ok. Merged.
