---
id: TSK-014
title: Plan an apply — what a template does to a project, before anything is written
status: completed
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
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-10-11: submission ff467cf on task/TSK-014-apply-plan (worker's decisions (a)–(g) in the submission: handler by
  extension; untouched targets not managed; lock merge type = first effective fragment's; executable = existing OR
  fragment; extra code marks for `.git` segments; directory fragments expanded). Worker's lines:
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — `base = false` records that the apply created the file and `ManagedFile.executable` is filled from `LibraryStore::is_executable`; the plan sets has_base from whether the target existed
  Wiki: must-read wiki/pages/core/history/project-files.md — `compose_save` refuses files the history doesn't list or whose base disagrees with has_base; the plan builds both from the same targets and returns compose_save's refusals as ApplyError::History
  Wiki: must-read wiki/pages/core/library/flattening.md — entries come in apply order with merged variables (outer wins); targets are combined in first-appearance order
  Wiki: must-read wiki/pages/security/README.md — hooks, MCP servers, executables, .envrc and scripts must be marked in every diff; implemented as CodeRisk
  Wiki: also used wiki/pages/core/rendering/README.md, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/core/formats/text-and-whole-file.md (caller writes the fragment itself when the target does not exist), wiki/pages/core/library/templates.md (ADR-011 defaults)
  Wiki: read wiki/pages/core/history/update-and-unapply.md, wiki/pages/core/formats/handler-pitfalls.md, wiki/pages/core/formats/markdown/merge-and-replace.md, wiki/pages/core/formats/toml.md
  Wiki: created wiki/pages/core/history/apply-plan.md
  Wiki: updated wiki/pages/core/history/README.md, wiki/pages/core/history/update-and-unapply.md (description only, no rule changed), wiki/pages/security/README.md (description of marks), wiki/pages/core/library/templates.md (link)
  Wiki: missing — how a target's format handler is chosen was undocumented (no code did it before); now in apply-plan.md
  Wiki: saved ~15 min (ports-and-adapters.md, project-files.md: port signatures and compose_save contract) | cost ~5 min (searching for handler selection by extension, which did not exist)
  Dependency: sha2 0.10 (default-features off) — plan identifier for ADR-014's `--yes` only-for-the-dry-run-plan rule; needs collision resistance because a library could switch content between the dry run and the run — alternatives: std DefaultHasher (no dependency, but 64-bit SipHash with known keys, so an attacker can find collisions; only stable within one build), a hand-written SHA-256 (more code to maintain) — 8 new crates (sha2, digest, block-buffer, crypto-common, generic-array, typenum, cpufeatures, version_check), all MIT/Apache-2.0, RustCrypto-maintained, pure Rust, no native build, no IO
  Proposed: records/build/software-development-and-management/proposed/shared-test-doubles.md
  Proposed: records/build/software-development-and-management/proposed/targets-inside-git-folder.md
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (blocking: a new target's first fragment skips `combine`, so a merge
  type its handler lacks is accepted for a new file and refused for an existing one; non-blocking: an all-skipped
  apply still writes a lock naming the template → TSK-031 must say "nothing will be managed"). Reviewer's lines:
  Dependency: sha2 0.10 (default-features off) — accepted — a cryptographic plan identifier is needed for ADR-014's `--yes`-only-the-dry-run-plan rule against a library that changes in between. The standard library's `DefaultHasher` is neither collision-resistant nor stable across builds, and a hand-written SHA-256 would be code we maintain. 8 new crates (sha2, digest, block-buffer, crypto-common, generic-array, typenum, cpufeatures, version_check), checked in the Cargo.lock diff. All are MIT/Apache-2.0 and RustCrypto-maintained, pure Rust, with no native build and no IO, network or process access. Well below the ADR-012 decision 3 thresholds. The worker left it out of wiki/pages/architecture/workspace.md's accepted list on purpose; the librarian should add it once merged.
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — `base = false` records that the apply created the file; the executable flag comes from `LibraryStore::is_executable` into `ManagedFile.executable`
  Wiki: must-read wiki/pages/core/history/project-files.md — `compose_save` refuses a file the history does not list or whose base disagrees with `has_base`, and refuses managed files inside `.ctxm/`
  Wiki: must-read wiki/pages/core/library/flattening.md — entries come in apply order with merged variables, the linking template on top (ADR-007 precedence)
  Wiki: must-read wiki/pages/security/README.md — changes that can run code (hooks, permissions, MCP servers, executables, `.envrc`, scripts) are marked in every diff
  Wiki: also used wiki/pages/core/library/template-toml.md (the rule behind finding 1), wiki/pages/core/library/templates.md, wiki/pages/core/formats/text-and-whole-file.md, records/design/architecture-management/ADR-012-dependency-decisions.md, wiki/pages/architecture/workspace.md, wiki/pages/development/working-in-worktrees.md (probe crates), agents/reviewer/mutation-probe-copy-nix.md
  Wiki: read wiki/pages/testing/probe-matrices.md
  Wiki: missing — wiki/pages/testing/probes/history-lock-probes.md was not read (the lock format is unchanged in this task)
  Wiki: saved ~10 min (template-toml.md named exactly the check the apply must run; mutation-probe-copy-nix.md gave the probe command)
- 2026-10-11: back to the worker, review round 2/3; main has TSK-030 and TSK-032 (lib.rs shared line) — the worker
  brings main in.
- 2026-10-11: round 2 submission d90e723 (after merging main, e3a8381): a new target's first fragment goes through
  `combine` against an empty file to check its merge type; finding 2 documented. Worker's lines:
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — the lock's merge_type per file must be one a handler can merge for update; the new check keeps a new file from recording an unsupported one
  Wiki: must-read wiki/pages/core/history/project-files.md — compose_save builds the write plan from the same history, unchanged by this fix
  Wiki: must-read wiki/pages/core/library/flattening.md — entries are applied in order; only the first fragment of a new target needed the extra check
  Wiki: must-read wiki/pages/security/README.md — code-running marks unchanged
  Wiki: also used wiki/pages/core/library/template-toml.md (merge-type support is checked only in `combine`, so every entry must go through it)
  Wiki: updated wiki/pages/core/history/apply-plan.md
  Wiki: saved ~5 min (template-toml.md: the reviewer's citation located the rule immediately) | cost ~0 min
  Dependency: sha2 0.10 — accepted by the reviewer in round 2 (no change)
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (regression probe over every supported merge type on new targets; nitpick: the
  apply-plan page lost its tests line). Reviewer's lines:
  Dependency: sha2 0.10 (default-features off) — accepted (round 1; unchanged) — a cryptographic plan identifier for ADR-014's `--yes` rule. It adds 8 pure-Rust MIT/Apache-2.0 RustCrypto crates with no native build and no IO, well under the ADR-012 decision 3 limits. Once merged, it should be added to the accepted list in wiki/pages/architecture/workspace.md.
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — the lock records one merge_type per file; it must be one the file's handler can merge, which the new check ensures for created files
  Wiki: must-read wiki/pages/core/history/project-files.md — `compose_save` builds the write plan from the history; unchanged by the fix
  Wiki: must-read wiki/pages/core/library/flattening.md — entries come in apply order; only the first fragment of a new target skipped `combine`
  Wiki: must-read wiki/pages/security/README.md — code-running marks; unchanged in this round
  Wiki: also used wiki/pages/core/library/template-toml.md (apply must run `combine` for every entry), agents/reviewer/apply-plan-probes.md (probe recipe from round 1)
  Wiki: saved ~10 min (agents/reviewer/apply-plan-probes.md: probe set-up reused as is)
