---
id: TSK-083
title: "CLI: ctxm template new and ctxm template add"
status: completed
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
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-11-02: submitted 361aee9 (build, lint, test, check-wiki ok; scenarios.sh TSK-083 lines ok). Worker found a core defect (an empty new template plans as no change, so nothing is stored); worked around in the CLI by refusing `template new` without a description.
- Wiki: must-read wiki/pages/cli/apply-command.md — every core error becomes exit 1 with the core's message, which is already escaped; I mapped `AuthorError`/`WriteError` the same way
- Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — write through `Output::line`, never `println!`; escape once (`WriteError`/`AuthorError` already escape names)
- Wiki: must-read wiki/pages/cli/porcelain.md — every field escaped through the record grammar; a classifying field holds a fixed word (`CodeRisk::name()` for `mark`)
- Wiki: must-read wiki/pages/core/authoring.md — an edit's request is the whole template after the save; `Kept` keeps the existing fragments; `entries[].risks` gives the marks
- Wiki: also used wiki/pages/core/storing-authored-templates.md, wiki/pages/development/working-in-worktrees.md, wiki/pages/development/wiki-pages.md
- Wiki: updated wiki/pages/cli/README.md (a template new/add section and decisions), wiki/pages/cli/porcelain.md (the new kinds)
- Wiki: missing a dedicated page `cli/template-command.md`: wiki/pages/cli/ already has 10 items (the limit), so the details went into README in short form; the librarian may split the folder
- Wiki: saved ~10 min (core/authoring.md) | cost ~5 min (where the 200-line rule and the wiki folder limit live)
- Proposed: records/build/software-development-and-management/proposed/empty-new-template-not-stored.md
- Proposed: records/build/software-development-and-management/proposed/template-records-outside-porcelain.md
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: CHANGES REQUESTED (1 blocking: `template add` with `--as` inside the template's own directory fragment silently adds a file to that entry, unmarked in the output; 2 non-blocking). Back to the worker.
- Wiki: must-read wiki/pages/cli/apply-command.md — every core error becomes exit 1 with the core's escaped message, and the review marks code with `!! CAN RUN CODE` under the file line (which `add` copies)
- Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — template-supplied text is always printed escaped through the core's `escaped`; checked in `stored.rs` and the `--as` error (`shown`)
- Wiki: must-read wiki/pages/cli/porcelain.md — every field goes through `record`, and classifying fields use the core's `name()` words (`CodeRisk::name()` for `mark`)
- Wiki: must-read wiki/pages/core/authoring.md — an edit may write into the template's own files, `SharedFragment` guards only other templates' directory fragments, and the plan marks a kept directory fragment per file, written files included (the basis of finding 1)
- Wiki: also used wiki/pages/core/storing-authored-templates.md (via library-git `store_template`/`refuse_if_stale`), .claude/rules/clean-code.md
- Wiki: missing a front-end note that "adding" a file can land inside the template's own directory fragment (core/authoring.md or cli/README.md)
- Wiki: saved ~10 min (core/authoring.md) | cost ~5 min (whether a wiki line-width rule exists; none found)
- 2026-11-02: resubmitted 99ac1c2 (review round 2/3; build, lint, test, check-wiki ok).
- Wiki: must-read wiki/pages/core/authoring.md — "a kept directory fragment is marked per file below its target, files written into it included"; the core's `Usage` leaves out the template being authored, so the CLI must guard its own folder fragments
- Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — the new refusal escapes its paths once with `escaped` and exits 1
- Wiki: must-read wiki/pages/cli/porcelain.md — no new record kinds; this round only rewrapped the page
- Wiki: must-read wiki/pages/cli/apply-command.md — the refusal is checked before anything is stored, like apply's checks before the write
- Wiki: updated wiki/pages/cli/README.md (the guard now covers folder fragments), wiki/pages/cli/porcelain.md (rewrap)
- Wiki: saved ~5 min (core/authoring.md) | cost ~0 min
- Proposed: records/build/software-development-and-management/proposed/template-records-outside-porcelain.md (joined: the copied mark line, from review finding 3)
- 2026-11-02: to reviewer, review round 2/3.
- 2026-11-02: review round 2/3: PASS on 99ac1c2.
- Wiki: must-read wiki/pages/cli/apply-command.md — every refusal is exit 1 with an escaped message, checked before anything is written; the new refusal follows that
- Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — template-supplied text is printed through the core's `escaped`; both paths in `entered_folder` are escaped once
- Wiki: must-read wiki/pages/cli/porcelain.md — no new record kinds this round; the rewrapped paragraph keeps its meaning
- Wiki: must-read wiki/pages/core/authoring.md — `Usage` leaves out the template being authored, so the CLI has to guard its own folder fragments, and now does
- Wiki: read wiki/pages/cli/README.md (the updated TSK-083 section)
- Wiki: saved ~5 min (core/authoring.md) | cost ~0 min
- Proposed: records/build/software-development-and-management/proposed/template-records-outside-porcelain.md (joined by the worker for round 1's finding 3; nothing new from me)
