---
id: TSK-081
title: "Core: plan a template written from scratch"
status: completed
requirement: REQ-004
release: 0.4
milestone: 1
branch: task/TSK-081-author-plan-core
depends_on: []
scope: [crates/core/src/library/author/**, crates/core/src/library/mod.rs, crates/core/src/library/writer.rs, crates/core/src/library/tests.rs, crates/core/src/library/tests/memory_store.rs, crates/core/src/library/tests/author*.rs, wiki/pages/core/library/**, wiki/pages/core/authoring.md, wiki/pages/core/README.md, wiki/pages/architecture/ports-and-adapters.md]
wiki:
  - wiki/pages/core/library/editing-descriptions.md   # the refusals and the read-at commit of the description save
  - wiki/pages/core/library/following-and-copying.md   # fragments a composed template owns; who else uses them
  - wiki/pages/core/library/templates.md   # merge types, entries, targets
  - wiki/pages/testing/library-path-probes.md   # hostile names and targets to try
  - wiki/pages/architecture/ports-and-adapters.md   # a new port method and its adapter
  - wiki/pages/development/rust-workspace.md   # crate layout, running one crate's tests
  - wiki/pages/core/library/README.md   # the area's overview
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/core/library/writing-copies.md   # closest model: the LibraryWriter port, store_copy, what a write plan holds
- wiki/pages/core/library/template-toml.md   # the template.toml the plan must produce and read back
- wiki/pages/core/history/plans/apply-plan.md   # the code marks (risks) this plan must carry as apply does

## Goal
The core can turn a template written from scratch, or an edit of a local template, into a checked plan: its name,
description, variables, and entries with each entry's target, merge type, `render` and fragment content. A
library writer can store that plan as one change. Each file that can run code is marked, so every front end can show
the mark before saving (REQ-004; ADR-019 §1–4).

## Acceptance criteria
```gherkin
Scenario: a new template is planned
  Given a name, a description, variables and two entries with content, targets and merge types
  When I plan a new template
  Then the plan holds a template.toml and the fragment files under local/fragments/<name>/, and reading the planned template.toml gives back what I gave

Scenario: an edit of a local template is planned
  Given a local template made by hand, by compose or by this planner
  When I plan an edit that changes one entry, adds one and drops one
  Then the plan changes only those, keeps the files of hand-made templates where they are, and lists for removal only own fragments no other template uses

Scenario: bad input is refused with a reason
  Given a taken or malformed name, a target inside .git or outside the project, an unknown merge type, two entries with the same target and fragment, or an invalid variable name
  When I plan
  Then nothing is planned and the refusal names the problem

Scenario: files that can run code are marked
  Given entries whose targets are hooks or settings, .mcp.json, an executable file, .envrc or a script
  When I plan
  Then each such entry carries a can-run-code mark with its reason, as apply marks it (ADR-008)

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and compose, flatten and the description save behave as before
```

## Constraints
- The core does no IO (ADR-002). ADR-003, ADR-015 (targets) and ADR-019 apply. The port method is added to
  `LibraryWriter`; the git adapter implements it in TSK-082 (until then it may answer "not supported", if the
  workspace must build).

## Out of scope
- The git write (TSK-082), the CLI (TSK-083), the API and the screens.

## Testing notes
- Core unit tests on the in-memory store; hostile names, targets and content.

## Release notes
- None (internal; the feature is visible with TSK-083 and TSK-085).

## Log
- 2026-11-01: written by the Leader from REQ-004 and the v0.4 plan (approved by the owner, 2026-11-01: "approved").
  Librarian references before dispatch.
- 2026-11-01: librarian batch d62a6ec set `wiki:` and Must read. Flags: no editor model page until TSK-085 (recheck TSK-086/087 Must read after it merges); web-ui/screens/ is full (10 items).
- 2026-11-01: dispatched to worker (worktree), milestone 1 wave 1.
- 2026-11-02: resumed after the session break; submitted f730949 (scripts/check.sh exit 0; 36 author tests).
- 2026-11-02: scope extended by the Leader: wiki/pages/core/authoring.md, wiki/pages/core/README.md,
  wiki/pages/architecture/ports-and-adapters.md (core/library/ is at the 10-item limit; text pages may be shared).
- Wiki: must-read wiki/pages/core/library/writing-copies.md — the store_copy commit carries NewFragment {path, bytes, executable} and refuses occupied paths (also a file on the way); reused NewFragment and the "file on the way" check for written fragments
- Wiki: must-read wiki/pages/core/library/template-toml.md — canonical paths via check_relative/check_storable, variable name rules, unknown keys refused; the planned text must read back through Manifest::parse
- Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — risks come from the public apply::risks_of(path, content, executable); used it so marks equal apply's
- Wiki: read wiki/pages/core/library/editing-descriptions.md, following-and-copying.md, templates.md, README.md, wiki/pages/testing/library-path-probes.md, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/development/rust-workspace.md
- Wiki: also used .claude/rules/clean-code.md, records ADR-019, REQ-004, v0.4 plan and TSK-082..084 (to shape the API for the next tasks)
- Wiki: created wiki/pages/core/authoring.md
- Wiki: updated wiki/pages/core/README.md, wiki/pages/core/library/README.md, wiki/pages/architecture/ports-and-adapters.md (third write)
- Wiki: missing — toml_edit table positions (set_position only, no reset; new tables follow the previous table when rendered), now noted in authoring.md only through the fallback
- Wiki: saved ~15 min (writing-copies.md, apply-plan.md) | cost ~5 min (the library folder's item limit and where to put the page)
- Proposed: records/build/software-development-and-management/proposed/wiki-core-library-folder-full.md
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: CHANGES REQUESTED (2 blocking: a written file inside another template's directory
  fragment; marks and flatten check miss new files below a kept directory fragment; 3 non-blocking). Back to the worker.
- Wiki: must-read wiki/pages/core/library/writing-copies.md — the git writer refuses a new path that is used or has a file on the way. That is the same "free path" notion the planner reuses, and it does not cover a path inside another template's directory fragment.
- Wiki: must-read wiki/pages/core/library/template-toml.md — names and targets use the canonical form (check_relative); a stored name also has no .git segment (check_storable). Used it to confirm the name and target refusals.
- Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — an apply flattens a directory fragment into one file per file below it, each marked by risks_of on its target. That is why the missing mark in finding 2 differs from what apply marks.
- Wiki: read wiki/pages/core/authoring.md (new), wiki/pages/architecture/ports-and-adapters.md, records ADR-019, REQ-004
- Wiki: missing — writing a new file below a folder that is someone's directory fragment changes that template (noted in /home/adam/projects/context-manager/agents/reviewer/library-directory-fragment-writes.md)
- Wiki: saved ~10 min (apply-plan.md, writing-copies.md) | cost ~10 min (how to probe the core without changing the worktree)
- 2026-11-02: resubmitted 11217dc (review round 2/3; check.sh exit 0; 38 author tests). Finding 5 filed as a proposal (copy/mod.rs out of scope).
- Wiki: must-read wiki/pages/core/library/writing-copies.md — a path is occupied by a file, a folder, or a file on the way; the "folder holding the path" case is what finding 1 added on the usage side
- Wiki: must-read wiki/pages/core/library/template-toml.md — canonical paths via check_storable; unchanged in this round
- Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — a directory fragment becomes one file per file below the target, each marked by risks_of; the marks now follow this over the planned store
- Wiki: updated wiki/pages/core/authoring.md (shared directory refusal, drop-then-write order, unreadable-template gap, marks over the PlannedStore; kept at 600 words by tightening the wording, no facts cut)
- Wiki: saved ~5 min (apply-plan.md) | cost ~0 min
- Proposed: records/build/software-development-and-management/proposed/shared-template-name-check.md
- 2026-11-02: to reviewer, review round 2/3.
- 2026-11-02: review round 2/3: PASS on 11217dc.
- Wiki: must-read wiki/pages/core/library/writing-copies.md — a new path is occupied by a file, a folder or a file on the way. Round 2 adds the case of a folder that is another template's directory fragment, on the usage side.
- Wiki: must-read wiki/pages/core/library/template-toml.md — names and targets use check_storable (canonical form, no .git segment); nothing about them changed in this round.
- Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — an apply turns a directory fragment into one file per file below its target, each marked by risks_of. The marks are now computed the same way over the planned store.
- Wiki: read wiki/pages/core/authoring.md (round-2 changes)
- Wiki: also used /home/adam/projects/context-manager/agents/reviewer/library-directory-fragment-writes.md (my round-1 note)
- Wiki: saved ~5 min (my own round-1 note) | cost ~0 min
- Proposed: records/build/software-development-and-management/proposed/shared-template-name-check.md (filed by the worker; I filed nothing)
