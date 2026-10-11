---
id: TSK-014
title: Plan an apply — what a template does to a project, before anything is written
status: working
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-014-apply-plan
depends_on: [TSK-013, TSK-025, TSK-028]
scope: [crates/core/src/apply/** (new), crates/core/src/lib.rs (one line `pub mod apply;`, shared with TSK-030), crates/core/Cargo.toml (dependency lines, ADR-012), Cargo.toml (workspace dependency lines), Cargo.lock, tests/vectors/** (new apply cases only, if the harness needs none of its code changed), wiki/pages/core/history/**, wiki/pages/security/README.md, wiki/pages/core/library/templates.md]
wiki:
  - wiki/pages/core/history/update-and-unapply.md   # the review step the plan feeds; what update will later need from the history
  - wiki/pages/core/formats/handler-pitfalls.md   # byte cases when fragments are combined onto an existing file
  - wiki/pages/core/formats/markdown/merge-and-replace.md   # CLAUDE.md merge by section, fragment order
  - wiki/pages/core/formats/toml.md   # toml-merge targets and handler warnings
  - wiki/pages/core/rendering/README.md   # variables, defaults, project built-ins, named errors
  - wiki/pages/architecture/ports-and-adapters.md   # LibraryStore and ProjectFiles signatures, MemoryProject
  - wiki/pages/testing/golden-vectors.md   # only if an apply vector is added
  - wiki/pages/testing/probe-matrices.md   # reviewer: probe shapes for handlers and rendering
  - wiki/pages/testing/probes/history-lock-probes.md   # reviewer: lock and history probes
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-007, ADR-008, ADR-014; re-cut of TSK-014 by the Leader)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/history/ctxm-folder.md   # closest model: the history the plan records (lock, base, rendered, executable flag)
- wiki/pages/core/history/project-files.md   # `compose_save` and the write plan the caller runs; what planning must not break
- wiki/pages/core/library/flattening.md   # the ordered entries and merged variables a template yields
- wiki/pages/security/README.md   # which changes can run code and must be marked

## Goal
The core can say exactly what applying a template to a project will do — every target file's new content, its merge
type, warnings, which changes can run code — and give the write plan and history that make it happen, so the CLI
(TSK-031) and later the web UI can show it for review and then write it (ADR-008, ADR-014 §3).

## Acceptance criteria
```gherkin
Scenario: a template of three fragments meets an existing CLAUDE.md
  Given a template whose fragments target CLAUDE.md (markdown-merge, two fragments) and .claude/settings.json (new file)
    and a project whose CLAUDE.md exists
  When the apply is planned
  Then each target's new content is the fragments combined onto the existing file in template order, CLAUDE.md's
    base is its bytes before the apply, settings.json is recorded as having no base, and the history names the
    template, its commit and the project values

Scenario: the plan says which changes can run code
  Given targets that are executable, `.envrc`, `.mcp.json`, a Claude settings file and a script starting with `#!`
  When the apply is planned
  Then each of them is marked as able to run code, a plain Markdown file is not, and the plan counts the marked changes

Scenario: variables come from defaults and project values
  Given a rendered fragment using `lang` with a template default and a project value `lang=go`
  When the apply is planned
  Then the project value wins (ADR-007), it is recorded in the history, and a variable with no default and no value
    is a named error before any content is produced

Scenario: the plan has a stable identity
  Given the same library commit, project files and values
  When the apply is planned twice
  Then both plans have the same identifier, and a change to any input byte, value or merge type changes it

Scenario: nothing is planned that cannot be written
  Given a project that already has a history for this template, or a target refused by a handler or the write plan
  When the apply is planned
  Then a named error says why (an applied template points to `update`) and no plan is produced
```

## Constraints
- Pure core (ADR-002): input comes through `LibraryStore` and `ProjectFiles` (reads only); output is a plan the
  caller writes with `ProjectFiles::write_all` via `compose_save`.
- Defaults per ADR-011 (Markdown → markdown-merge, TOML → toml-merge, anything else → skip and warn); handler
  warnings reach the plan.
- Executable flags come from `LibraryStore::is_executable` (TSK-025) into `ManagedFile.executable`.
- One template per project in 0.1: applying a second, different template is refused with a named error (Leader
  decision 2026-10-11; templates are composed by joining, ADR-003; the lock keeps its list for later).
- The plan identifier is stable across runs of the same build; dependencies per ADR-012.

## Out of scope
- The `apply` command, its prompt and output (TSK-031); status and diff (TSK-030); update (TSK-015).

## Testing notes
Plan against an in-memory library and project (`MemoryProject`); check the plan's content byte for byte and that
nothing is written by planning.

## Release notes
(internal) ctxm can work out what an apply will do before it touches your files.

## Log
- 2026-10-11: re-cut by the Leader: the milestone 3 item "TSK-014 apply/status/diff" is split into TSK-014 (core apply
  plan), TSK-030 (status and diff) and TSK-031 (the `apply` command with the review step). Milestone 3, wave 3.
- 2026-10-11: librarian batch 3a68df1 set `wiki:` and Must read. Dispatched to worker (worktree), wave 3 in parallel.
