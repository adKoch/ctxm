---
id: TSK-161
title: "CLI: ctxm draft — add, remove, add-file, remove-file, show and drop"
status: completed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-161-cli-draft
depends_on: [TSK-160, TSK-167]
scope: [crates/cli/src/cli.rs, crates/cli/src/commands.rs, crates/cli/src/commands/draft.rs, crates/cli/src/commands/draft/**, crates/cli/src/porcelain/draft*.rs, crates/cli/src/porcelain.rs, tests/e2e/tests/cli_draft*.rs, docs/cli.md, wiki/pages/cli/draft-command/**, wiki/pages/cli/README.md, wiki/pages/cli/porcelain.md]
wiki:
  - wiki/pages/core/history/ctxm-folder/draft-apply.md   # `PreviewError::NoTemplate`, what apply will do with the draft (TSK-170 uses it); not for this task to change
  - wiki/pages/core/history/ctxm-folder/own-layer.md   # the project's own layer a draft starts from, and how it is named
  - wiki/pages/cli/output-and-exit-codes.md   # ADR-014 conventions: exit codes, escaping, `--porcelain` (560 words: do not add)
  - wiki/pages/core/history/plans/attribution.md   # where a part comes from: the marks `draft show` prints
  - wiki/pages/cli/library-and-config.md   # opening the library and the project history from a command
  - wiki/pages/core/history/plans/update-whole.md   # the flattening/whole plan the preview shares
  - wiki/pages/core/library/flattening.md   # template order and the own layer in the flattened result
  - wiki/pages/testing/e2e.md   # `cli_sandbox`, temporary projects and a test library
  - wiki/pages/cli/README.md   # in scope: add the `draft-command/` row (537 words: trim the intro list while there)
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/history/ctxm-folder/draft-preview.md   # what core returns: files, line marks, difference to the disk (`--out` and `show` print this)
- wiki/pages/cli/porcelain.md   # record kinds and fixed words; the new `draft` kinds are added here (481 words)

[worker, reviewer]
- wiki/pages/cli/template-command.md   # closest model: a new subcommand family with a request, refusals, marks and porcelain
- wiki/pages/core/history/ctxm-folder/draft.md   # the stored draft: add/remove, own files, targets inside `.ctxm/` refused, drop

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
- 2026-11-18: references set by the librarian (d5b60060). Dispatched to worker (wave 9, parallel with TSK-169).
- 2026-11-18: submission 7ffa4152. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — `preview_draft` returns `DraftPreview { draft_commit, commit, id, files }` with one `LineMark` per content line and `library_changed()`; `show`, `show <file>` and `--out` print this.
  Wiki: must-read wiki/pages/cli/porcelain.md — records go through `record` (escaped), kinds are split into modules under `porcelain/`, and new kinds are added there and in docs/cli.md; I added `porcelain/draft.rs`.
  Wiki: must-read wiki/pages/cli/template-command.md — model for a subcommand family: the core plans and refuses, and the CLI reads only the named file and adds "nothing was written" to refusals.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — `compose_draft` returns a WritePlan the caller runs with `write_all`, its checks refuse targets inside `.ctxm/`, and `compose_draft_removal` can drop a draft that no longer reads.
  Wiki: read wiki/pages/core/history/ctxm-folder/draft-apply.md (`PreviewError::NoTemplate`), own-layer.md, wiki/pages/cli/output-and-exit-codes.md, wiki/pages/core/history/plans/attribution.md, wiki/pages/testing/e2e.md
  Wiki: created wiki/pages/cli/draft-command/README.md
  Wiki: updated wiki/pages/cli/README.md (new `draft-command/` row; the intro list is trimmed to the commands without a page, 537 → 480 words), wiki/pages/cli/porcelain.md (draft module and kinds)
  Wiki: missing — nothing says `escaped_keeping_lines` is `pub(crate)` and not available to the CLI; it is now noted in draft-command/README.md
  Wiki: saved ~15 min (draft.md and draft-preview.md: the API in one read) | cost ~5 min (looking for a public content-escaping function)
  Proposed: records/build/software-development-and-management/proposed/draft-show-content-escaping.md
- 2026-11-18: review round 1: CHANGES REQUESTED (blocking: no test of `--out`'s symlink and `..` refusals). Sent back to the worker (review round 2/3).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — `preview_draft` returns `DraftPreview` with one `LineMark` per content line and `library_changed()`; I checked that `marked_lines` and `origins` map these the same way in plain text and porcelain.
  Wiki: must-read wiki/pages/cli/porcelain.md — new kinds go in a module under `porcelain/` through `record` (tab-separated, escaped) and in docs/cli.md; I checked `porcelain/draft.rs` and the seven rows in docs/cli.md.
  Wiki: must-read wiki/pages/cli/template-command.md — the core plans and refuses, and the CLI reads only the named file and adds "nothing was written"; `edit.rs` follows this (`compose_draft` refuses, `refused()` adds the suffix).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — `compose_draft` returns a WritePlan the caller runs with `write_all` and refuses targets inside `.ctxm/`; `compose_draft_removal` drops a draft that no longer reads, which `drop_draft` relies on by checking only for the file.
  Wiki: also used .claude/rules/clean-code.md, crates/project-fs (transaction and validation behaviour of `write_all`)
  Wiki: missing — guidance on which cases a "write only outside the project" guard must test (symlinks, `..`, dangling links); I put a note in agents/reviewer/output-folder-outside-project-checks.md
  Wiki: saved ~10 min (draft.md: removal and validation behaviour in one read) | cost ~10 min (how `ProjectDir::write_all` behaves at a root that is not a project)
- 2026-11-18: round-2 submission 108f5a5e. Sent to reviewer (round 2).
  Wiki: updated wiki/pages/cli/draft-command/README.md (Tests: one refusal per branch of the `--out` guard; a failed write leaves the folders `create_dir_all` made)
  Wiki: saved ~0 min | cost ~0 min
  Proposed: records/build/software-development-and-management/proposed/shared-library-source-name.md
- 2026-11-18: review round 2 PASS (the two new --out tests confirmed by mutation). Merged cb6c0f5d; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — `preview_draft` gives the files `--out` writes (unchanged since round 1; I rechecked only the parts round 2 changed).
  Wiki: must-read wiki/pages/cli/porcelain.md — record kinds are unchanged in round 2; no new porcelain.
  Wiki: must-read wiki/pages/cli/template-command.md — refusals add "nothing was written"; the new tests check exit 1 and an unchanged project for each refusal.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — the draft's edits are unchanged in round 2.
  Wiki: read wiki/pages/cli/draft-command/README.md (Tests paragraph updated)
  Wiki: saved ~0 min | cost ~5 min (running a mutation without touching the worktree; the steps are now in my note)
  Proposed: records/build/software-development-and-management/proposed/shared-library-source-name.md (joined as finder)
