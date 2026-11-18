---
id: TSK-151
title: "Core: flatten an ordered list of templates as one whole"
status: completed
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-151-flatten-a-list
depends_on: []
scope: [crates/core/src/library/flatten.rs, crates/core/src/library/flattened.rs, crates/core/src/library/copy/overlay.rs, crates/core/src/library/copy/mod.rs, crates/core/src/library/mod.rs, crates/core/src/lib.rs, crates/core/src/library/tests/linking.rs, crates/core/src/library/tests/flatten_list*.rs, crates/core/src/library/tests.rs, wiki/pages/core/library/flattening.md]
wiki:
  - wiki/pages/core/library/template-toml.md   # the links field and the flatten result with variables
  - wiki/pages/core/library/lineage.md   # another walk over links; check shapes of cycles
  - wiki/pages/development/rust-workspace.md   # crate layout and test conventions
  - wiki/pages/development/wiki-pages.md   # the task edits flattening.md
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/flattening.md   # the page of the code being extended: order, diamonds, cycles, source
- wiki/pages/core/library/joining.md   # which entry wins for the same fragment and target

## Goal
Core can flatten an ordered list of templates (and, later, a project's own layer) as if one links-only template
linked them in that order, so a project with several templates is planned as one whole (REQ-009 §2.1, ADR-022 §1).

## Acceptance criteria
```gherkin
Scenario: two templates sharing a base flatten as one whole
  Given template A links coding, and template B links coding
  When the list [A, B] is flattened
  Then coding's entries appear once, A's entries come before B's, and each entry names the template it comes from

Scenario: the list's order decides like links do
  Given A and B both have an entry with the same fragment and target
  When [A, B] and [B, A] are flattened
  Then the result follows today's rules for two links in that order

Scenario: a list of one equals the template alone
  Given any template T
  When [T] is flattened
  Then the entries, variables and their order equal flattening T itself

Scenario: problems are reported as for links
  Given a list naming a template that is not in the library, or one whose links form a loop
  When it is flattened
  Then the same refusal as for a template linking it is returned, naming the template

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- No change to `template.toml` or to how a single template flattens; existing tests and vectors stay green.
- The whole has no name of its own in what callers see as an entry's source: sources are real template names.
- Library code only: no change to apply, update, unapply, history, CLI or server.

## Out of scope
- Using the list anywhere (TSK-153 on); the project's own layer (TSK-158).

## Testing notes
- Unit tests on the in-memory library store: shared base, order, list of one, missing template, loop.

## Release notes
- (with TSK-156) A project can use several templates at once.

## Log
- 2026-11-18: written by the Leader.
- 2026-11-18: references set by the librarian (24aa9eb). Dispatched to worker (wave 1, parallel with the other wave-1 task).
- 2026-11-18: submission e9ac6e60. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/library/flattening.md — a template is marked included only after it is walked, and the stack is checked first (sibling cycles); the list walk reuses `include` so that shape still holds
  Wiki: must-read wiki/pages/core/library/joining.md — for the same fragment and target the later link wins and keeps the first position; this is the rule the [A, B] / [B, A] test checks
  Wiki: read wiki/pages/development/wiki-pages.md
  Wiki: updated wiki/pages/core/library/flattening.md (flatten_list paragraph: naming, refusals, where settle lives; left `reviewed:` for the librarian)
  Wiki: saved ~5 min (flattening.md)
- 2026-11-18: review round 1 PASS (two non-blocking: `Flattened::template` is a display string for a list, TSK-153 decides whether callers may read it as a name; no test for a name listed twice). Merged f8a9a3d5; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/library/flattening.md — a template is marked included only after its walk and the stack is checked first, so cycles keep the same path; the list walk calls the same `include`, so the loop test's path matches a linker's
  Wiki: must-read wiki/pages/core/library/joining.md — compose_copy already flattens "a virtual template that links the sources in order"; flatten_list matches that model (later link wins, keeps first position)
  Wiki: also used .claude/rules/clean-code.md (function and file length limits)
  Wiki: saved ~5 min (flattening.md)
