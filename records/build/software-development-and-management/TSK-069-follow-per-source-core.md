---
id: TSK-069
title: "Core: compose follows or copies each source; clashes refused; optional description"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-069-follow-per-source-core
depends_on: []
scope: [crates/core/src/library/copy/**, crates/core/src/library/mod.rs, crates/core/src/library/tests/copying.rs, crates/core/src/library/tests/copy_modes.rs, crates/core/src/library/tests/copy_refusals.rs, crates/core/src/library/tests/linking.rs, crates/library-git/src/tests/copy_commit.rs, crates/library-git/src/tests/link_commit.rs, tests/e2e/tests/join_by_copy.rs, tests/e2e/tests/join_mixed.rs, wiki/pages/core/library/**]
wiki:
  - wiki/pages/core/library/template-toml.md   # template.toml format with description, link, forked-from
  - wiki/pages/core/library/templates.md   # fragments, target paths, merge types
  - wiki/pages/testing/git-writer-probes.md   # probes of the git writer
  - wiki/pages/testing/library-path-probes.md   # hostile names and paths
  - wiki/pages/testing/e2e.md   # e2e test layout
  - wiki/pages/architecture/ports-and-adapters.md   # the LibraryStore and LibraryWriter ports
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/joining.md   # closest model: compose_link and compose_copy, the CopyError refusals
- wiki/pages/core/library/writing-copies.md   # how the git library stores a plan: one commit, refusals
- wiki/pages/core/library/flattening.md   # entry order, overriding, variables: where a clash shows

[reviewer, tester]
- wiki/pages/testing/probe-matrices.md   # probe matrices for handler and library reviews

## Goal
A template can be composed so that each source is either followed (joined by link) or copied, mixed in one
template, in the order given; a clash between a copied and a followed source is refused and named; and the new
template can carry a Markdown description (REQ-003 §2.3, §2.5; ADR-017).

## Acceptance criteria
```gherkin
Scenario: a mix of followed and copied sources
  Given templates a, b and c in the library
  When I compose t from a (followed), b (copied) and c (followed)
  Then t links a and c and holds copies of b's fragments, in the order a, b, c, and forked-from names only b

Scenario: a followed source's later change reaches the new template
  Given t composed with a followed and b copied
  When a and b change in the library
  Then t's flattened entries show a's change and not b's

Scenario: a clash is refused and named
  Given a copied source and a followed source that set the same variable, or the same fragment and target
  When I compose
  Then nothing is written, and the refusal names the variable or the fragment and target and both sources

Scenario: a description is stored with the new template
  Given a description of several Markdown lines
  When I compose t with it
  Then t's template.toml holds it exactly and reading t gives it back

Scenario: earlier joins are unchanged
  Given templates composed all by link or all by copy, as 0.2 did
  When I flatten them and compose that way again
  Then the results are as before, and scripts/check.sh passes
```

## Constraints
- ADR-017; ADR-003 otherwise (cycles, diamonds, names). The core does no IO (ADR-002).
- The refusal is decided before anything is written; the stored commit is one commit, as today.

## Out of scope
- The HTTP API and the screens (TSK-072, TSK-073). Editing the description of an existing template (TSK-070).

## Testing notes
- Core unit tests on the in-memory store; the git library tests; e2e join tests against a real library.

## Release notes
- A composed template can follow some sources and copy others.

## Log
- 2026-10-31: written by the Leader from REQ-003 and the v0.3 plan (approved by the owner, 2026-10-31: "approved").
  Librarian references before dispatch.
- 2026-10-31: scope set so it does not overlap TSK-070 (wave 1): this task owns `library/mod.rs`; new tests go into the
  existing test files listed (the core and library-git test registries are TSK-070's or untouched).
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-10-31: dispatched to worker (worktree), milestone 2 wave 1.
- 2026-10-31: interrupted by the usage limit, resumed. Submission 1bc78ed (new `compose` with `ComposeSource { template,
  follow }` and description; clash finder; new `ComposeError` (not new `CopyError` variants, since the server matches
  every `CopyError`; TSK-072 maps it); compose_link/compose_copy unchanged; tests in copy_modes.rs (registry out of
  scope); e2e join_mixed.rs; new wiki page following-and-copying.md; checks pass). Worker's lines:
  Wiki: must-read wiki/pages/core/library/joining.md — compose_link refuses what compose_copy refuses by flattening a virtual linking template first (LinkingStore); compose reuses that for the shared refusals and cycles
  Wiki: must-read wiki/pages/core/library/writing-copies.md — a plan is stored by store_copy as one commit, fragments optional, so a mixed plan needs no writer change
  Wiki: must-read wiki/pages/core/library/flattening.md — an own entry beats a linked one and two entries are the same when fragment and target match: this defines the clash key and why clashes must be refused
  Wiki: also used wiki/pages/core/library/template-toml.md
  Wiki: created wiki/pages/core/library/following-and-copying.md (joining.md went over the 600-word limit, so this got its own page)
  Wiki: updated wiki/pages/core/library/joining.md, template-toml.md, README.md
  Wiki: saved ~10 min (joining.md: the existing compose_link/compose_copy structure and refusals)
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on 1bc78ed. Non-blocking: mod.rs:2 doc line too long; following-and-copying.md
  Clashes bullet should say a shared template clashes only when it brings entries or variables; the server must map
  `ComposeError` (TSK-072). Reviewer note copied to agents/reviewer/compose-mixed-equivalence.md for the librarian.
  Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/joining.md — compose_link refuses what compose_copy refuses by flattening a virtual linking template over the store first; I checked that compose calls the same check_request/flatten_sources first
  Wiki: must-read wiki/pages/core/library/writing-copies.md — store_copy stores any plan as one commit, fragments optional, so a mixed plan needs no writer change (checked in link_commit.rs: commit_count 3, status clean)
  Wiki: must-read wiki/pages/core/library/flattening.md — first place wins the position, own beats linked, otherwise the later one wins; I used this to check the places/seen/settings logic in compose.rs
  Wiki: must-read wiki/pages/testing/probe-matrices.md — its probe shapes cover handlers (line endings, unreadable content), not library composition; I used only its "throwaway probe" approach as a reason to trace diamonds by reasoning instead
  Wiki: read records/design/architecture-management/ADR-017-follow-per-source.md, wiki/pages/core/library/template-toml.md
  Wiki: missing probe matrix for library composition (diamonds, overrides across modes); a first note is in agents/reviewer/compose-mixed-equivalence.md
  Wiki: saved ~10 min (flattening.md: dedup and override rules made the equivalence check direct)
- 2026-10-31: merged into main.
