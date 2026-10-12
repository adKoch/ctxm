---
id: TSK-046
title: Core additions the local server needs — every project, compose by link, resolve with content, code marks
status: completed
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-046-core-for-the-server
depends_on: [TSK-017]
scope: [crates/core/src/registry/**, crates/core/src/library/** (compose by link only), crates/core/src/resolve/**, crates/core/src/apply/code.rs and crates/core/src/apply/mod.rs (making the code marks public only), crates/core/src/lib.rs (export lines only), crates/library-git/** (storing a linked template through the `LibraryWriter` port only), tests/vectors/** (none expected), wiki/pages/core/**, docs/api/README.md (the "What the core does not have yet" section only)]
wiki:
  - wiki/pages/core/history/resolve.md   # plan_resolve, its refusals and markers: the resolution with content extends it
  - wiki/pages/core/history/registry.md   # the registry model; every-project listing is added here
  - wiki/pages/core/library/writing-copies.md   # how the git library stores a composed template through LibraryWriter
  - wiki/pages/core/history/plans/apply-plan.md   # code-running marks and the plan identifier it follows
  - wiki/pages/core/library/flattening.md   # a linked template must flatten like its sources joined
  - wiki/pages/core/history/project-files.md   # the ProjectFiles port the content overlay replaces
  - wiki/pages/core/history/status-and-diff.md   # the diff a resolution review carries; /dev/null for a missing side
  - wiki/pages/testing/probes/mutation-and-mode-probes.md   # reviewer: mutation probes on refusals and the identifier
  - wiki/pages/server/local-security.md   # what the server may write: the plan it must match
rounds: { review: 2/3, defect: 0/3 }
found_by: [TSK-017 worker, TSK-017 reviewer]
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002, ADR-003, ADR-004, ADR-008)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/server/api-contract.md   # "What the core does not have yet": the four pieces this task builds
- wiki/pages/core/library/joining.md   # compose_copy: the model for compose by link and its refusals
- wiki/pages/core/history/resolve.md   # plan_resolve and the marker check the content resolution reuses
- wiki/pages/core/history/registry.md   # the registry model whose listing is extended

## Goal
The core has the four pieces the API contract names under "What the core does not have yet" (docs/api/README.md), so
the server (TSK-018) only wires them up: every registered project with its template, composing a template by link,
resolving a conflict with content the user wrote, and the code-running marks of that content (ADR-003, ADR-004,
ADR-008).

## Acceptance criteria
```gherkin
Scenario: every registered project with its template
  Given a registry with two templates and three projects
  When every registered project is listed
  Then each project's path comes once with its template, in a stable order, and an empty registry lists nothing

Scenario: compose a template by link
  Given two templates in the library
  When a new template is composed from them by link
  Then the library gains one commit whose `template.toml` links both sources in the given order, the new template
    flattens like the sources joined, and a taken or non-canonical name, no source, a source twice, a missing or
    broken source or a cycle is refused before anything is stored, as `compose_copy` refuses them

Scenario: resolve with content the user wrote
  Given a conflicted managed file and content without conflict markers
  When the resolution with that content is planned and written
  Then the file holds the content and the lock no longer records the file as conflicted, written all or nothing;
    content that still holds a conflict marker is refused naming the line, as `ctxm resolve` refuses it; a missing
    file is created with the flag the lock records; the plan has an identifier that changes when the lock, the file
    on disk or the content changes

Scenario: code marks of resolved content
  Given resolved content for a script, an executable file, `.envrc` or a Claude settings file
  When its review is planned
  Then it carries the same code-running marks an apply gives that path, flag and content
```

## Constraints
- Pure core (ADR-002); the git adapter only stores what the core composed, through the existing port.
- The CLI's behaviour does not change (`ctxm resolve` without content keeps its checks and output).
- Dependencies per ADR-012.

## Out of scope
- The server and its HTTP layer (TSK-018); the web UI (TSK-019, TSK-020).

## Testing notes
In-memory libraries and projects for the core; a temporary git library for the commit; mutation probes on the
refusals and the plan identifier.

## Release notes
(internal) The core can list all projects, compose by link and resolve with given content.

## Log
- 2026-10-12: created by the Leader from the contract's "What the core does not have yet" (TSK-017) and the TSK-017
  reviewer's note 7 (TSK-018 had no core scope). Milestone 4, wave 2, in parallel with TSK-019; TSK-018 follows.
- 2026-10-12: librarian batch set `wiki:` and Must read. Dispatched to worker (worktree), milestone 4 wave 2.
- 2026-10-12: submission 6882faa on task/TSK-046-core-for-the-server (`Registry::every_project`; `compose_link`
  reusing `CopyPlan`; `plan_resolve_with_content` with tag "ctxm resolve plan 1"; `apply::risks_of` public). Leader:
  the edit to wiki/pages/server/api-contract.md (description correction) is accepted; proposed
  `openapi-core-gaps-text` goes to TSK-018 (it owns docs/api next). Worker's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — the four pieces under "What the core does not have yet" (every project, compose_link, resolve with content plus its id, public risks_of)
  Wiki: must-read wiki/pages/core/library/joining.md — compose_copy refuses a taken/non-canonical name, no source, a source twice, a missing or broken source with CopyError before composing; compose_link reuses the same checks
  Wiki: must-read wiki/pages/core/history/resolve.md — refusal order NotManaged, NotListed, NotConflicted, Unreadable, MarkersLeft, and a missing file can be resolved; kept identical for the content variant
  Wiki: must-read wiki/pages/core/history/registry.md — Registry is a private BTreeMap<template, BTreeSet<path>>, so a sorted, deduplicated listing comes for free
  Wiki: also used wiki/pages/core/history/plans/apply-plan.md, wiki/pages/core/library/writing-copies.md, wiki/pages/core/history/status-and-diff.md, wiki/pages/core/history/project-files.md (via code)
  Wiki: updated wiki/pages/core/history/resolve.md, wiki/pages/core/history/registry.md, wiki/pages/core/library/joining.md, wiki/pages/core/library/writing-copies.md, wiki/pages/core/history/plans/apply-plan.md, wiki/pages/server/api-contract.md
  Wiki: saved ~15 min (resolve.md and joining.md: refusal order and the LinkingStore overlay pointed straight at the reusable code)
  Proposed: records/build/software-development-and-management/proposed/openapi-core-gaps-text.md (openapi.yaml and the README's operations table still say the core lacks these pieces; both are outside this task's scope)
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: CHANGES REQUESTED (blocking: an unchanged resolution carries no code marks, unlike an
  apply's review; non-blocking: two functions over 20 lines; a long doc line; identifier inputs overlap by design).
  Reviewer's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — an operation's core function must exist outside tests (grep `fn <name>`); `every_project`, `compose_link`, `plan_resolve_with_content` and the public `risks_of` all exist
  Wiki: must-read wiki/pages/core/library/joining.md — compose_copy refuses a taken or non-canonical name, no source, a source twice, a missing or broken source; I probed that compose_link inherits each of these (mutations of check_request and flatten caught)
  Wiki: must-read wiki/pages/core/history/resolve.md — refusal order NotManaged, NotListed, NotConflicted, Unreadable, MarkersLeft; a missing file can be resolved; I checked that the content variant keeps it (symlink with marker content gives Unreadable)
  Wiki: must-read wiki/pages/core/history/registry.md — Registry is a BTreeMap<template, BTreeSet<path>>, so `every_project` is sorted and each path comes once without extra work
  Wiki: also used wiki/pages/testing/probes/mutation-and-mode-probes.md (shared target with touch, "survives by construction" for derived identifier inputs), wiki/pages/core/history/plans/apply-plan.md, wiki/pages/core/library/writing-copies.md
  Wiki: missing nothing on how an apply's `risks` differ from `code_running_changes` for an unchanged file (risks on every file, count only on changed ones); noted in agents/reviewer/
  Wiki: saved ~10 min (mutation-and-mode-probes.md: probe script layout and the derived-input rule)
- 2026-10-12: back to the worker, review round 2/3.
- 2026-10-12: round 2 submission 4ad3006 (marks whenever content is given; code-running count only for written
  files; functions split). Worker's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — the resolution review mirrors apply's review (`change`, `executable`, `marks`), which is what finding 1 is about
  Wiki: must-read wiki/pages/core/library/joining.md — compose_copy refusals reused by compose_link (unchanged this round)
  Wiki: must-read wiki/pages/core/history/resolve.md — refusal order kept; its "With content" section now says how marks and code-running changes are counted
  Wiki: must-read wiki/pages/core/history/registry.md — registry model (unchanged this round)
  Wiki: also used wiki/pages/core/history/plans/apply-plan.md — `risks`: an apply marks every planned file and `code_running_changes` counts only created or modified ones
  Wiki: updated wiki/pages/core/history/resolve.md
  Wiki: saved ~5 min (apply-plan.md: how an apply counts marks and code-running changes was stated directly)
- 2026-10-12: dispatched to reviewer, review round 2.
- 2026-10-12: review round 2: PASS. Reviewer's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — the server is an adapter that calls the same core functions as the CLI, so the resolution's review must mark files as apply's review does (finding 1)
  Wiki: must-read wiki/pages/core/library/joining.md — compose_link's refusals are compose_copy's; their probes (link-no-check, link-no-flatten, link-reversed) are still caught
  Wiki: must-read wiki/pages/core/history/resolve.md — the "With content" section now says marks for any given content and a code-running count only for Create/Modify, which matches written.rs
  Wiki: must-read wiki/pages/core/history/registry.md — the registry is a BTreeMap of sets; `every_project` did not change this round
  Wiki: also used wiki/pages/testing/probes/mutation-and-mode-probes.md ("Resubmissions": diff the previous round's probe output), wiki/pages/core/history/plans/apply-plan.md
  Wiki: saved ~5 min (mutation-and-mode-probes.md: the resubmission diff and the "not applied" guard showed that three seds missed)
