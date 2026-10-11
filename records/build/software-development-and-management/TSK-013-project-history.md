---
id: TSK-013
title: Project history — .ctxm/ lock and stored copies, a project files port with all-or-nothing writes
status: submitted
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-013-project-history
depends_on: [TSK-010, TSK-011]
scope: [Cargo.toml (members, dependency lines), Cargo.lock, crates/core/src/lib.rs (registration line), crates/core/src/history/**, crates/project-fs/**, wiki/pages/core/history/**, wiki/pages/architecture/**, wiki/pages/security/**, wiki/pages/core/rendering/README.md (`.j2` decision only)]
wiki:
  - wiki/pages/security/README.md   # the path rule (ADR-008) as the whole security view
  - wiki/pages/core/rendering/README.md   # the ADR-007 `.j2` decision to record (page is near the word limit: put long text elsewhere)
  - wiki/pages/core/history/update-and-unapply.md   # how the history is used later (TSK-015); ADR-014 review step
  - wiki/pages/architecture/workspace.md   # a new adapter crate and dependency rules (ADR-012)
  - wiki/pages/core/library/templates.md   # canonical paths, merge types, executable flag in the model
  - wiki/pages/testing/library-path-probes.md   # path shapes to probe: absolute, `..`, symlink escapes
  - wiki/pages/testing/probing-refusals.md   # probing one refused construct per case
  - wiki/pages/development/rust-workspace.md   # adding a crate
  - wiki/pages/development/working-in-worktrees.md   # Cargo.lock merges with parallel tasks
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-008, ADR-014)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/writing-copies.md   # closest model for an adapter that writes with rollback (TSK-022): order, checks, cleanup
- wiki/pages/core/history/ctxm-folder.md   # the history model and the lock this task builds (ADR-004, ADR-014)
- wiki/pages/core/history/project-files.md   # the ProjectFiles port: all-or-nothing writes, paths inside the project
- wiki/pages/architecture/ports-and-adapters.md   # port in the core, adapter in its own crate; record the port's signatures here

## Goal
Each project records what ctxm put into it — the applied templates with their pins and project values, and per managed
file its `base` and `rendered` copies (ADR-004) — and ctxm writes a project's files through one port that never
leaves the project folder and changes either all of a plan's files or none (ADR-004, ADR-008).

## Acceptance criteria
```gherkin
Scenario: the lock records what was applied
  Given a template applied at commit C with project value lang = "go"
  When the history is saved and read back
  Then `.ctxm/ctxm.lock` holds the template, its source and commit C, the project values, and every managed file with
    its merge type and executable flag, and reading it back gives the same history

Scenario: base and rendered copies are kept per managed file
  Given CLAUDE.md existed before the first apply and .claude/settings.json did not
  When the apply's history is saved
  Then `.ctxm/` holds CLAUDE.md's base (its bytes before the apply) and both files' rendered output, and records that
    settings.json had no base

Scenario: a plan's files are written all or nothing
  Given a plan that writes three files and the third write fails
  When the plan is written
  Then the project's files and `.ctxm/` are exactly as before

Scenario: nothing is written outside the project
  Given a plan whose target path is absolute, contains "..", or passes through a symlink that leads outside the project
  When it is written
  Then it is refused with a named error and nothing is written

Scenario: project values follow the variable-name rule
  Given project values whose names are not identifiers or are reserved (`project`, `true`, ...)
  When the lock is saved or read
  Then they are refused with the same named error as template variables
```

## Constraints
- The core holds the history model and the lock format (pure); a new adapter crate (e.g. `crates/project-fs`) implements
  the `ProjectFiles` port on the real file system (ADR-002). Writes go through temporary files and renames, with a
  rollback that restores every touched file if any step fails.
- Executable flag per file comes from TSK-025's library model (if TSK-025 is not merged yet, carry the flag in the
  model and wire it when it lands — say which).
- Lock format: TOML, human-readable, stable ordering; canonical paths (TSK-010); a format version number.
- Decide the ADR-007 `.j2` opt-in suffix (adopt or drop) and record it in the rendering page.
- ctxm never edits `.gitignore` (ADR-014).
- Dependencies per ADR-012.

## Out of scope
- The commands (`apply`, `status`, ... TSK-014..016); 3-way update logic (handlers have it; TSK-015 wires it).

## Testing notes
Use temporary project folders; inject failures (a read-only file, a folder where a file goes) to prove rollback.

## Release notes
(internal) Projects remember what ctxm applied, safely.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 3; ADR-014 settled the CLI). Wave 1, parallel with
  TSK-025, TSK-026, TSK-027.
