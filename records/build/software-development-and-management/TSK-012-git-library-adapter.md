---
id: TSK-012
title: Git library adapter — read templates and fragments at a pinned commit, list templates
status: working
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-012-git-library-adapter
depends_on: [TSK-010]
scope: [Cargo.toml (members, dependency lines), Cargo.lock, flake.nix, flake.lock, crates/library-git/**, crates/core/src/library/store.rs, crates/core/src/library/tests/memory_store.rs, tests/fixtures/library/**, docs/setup.md, wiki/pages/architecture/**, wiki/pages/core/library/**]
wiki:
  - wiki/pages/core/library/storage-and-pins.md   # sections local/ and sub/, pins, offline rule
  - wiki/pages/core/library/templates.md   # fragment and target path rules the adapter hands to the core
  - wiki/pages/architecture/workspace.md   # where an adapter crate sits; dependency direction
  - wiki/pages/development/rust-workspace.md   # adding a member crate, workspace dependencies (ADR-012)
  - wiki/pages/development/working-in-worktrees.md   # Cargo.lock merges with parallel tasks; shell limits
  - wiki/pages/testing/library-path-probes.md   # path and symlink inputs worth trying on the adapter
  - wiki/pages/testing/tiers.md   # what the tester runs, including PATH stripped of git
  - wiki/pages/glossary/library-terms.md   # section, pin, subscription
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 2; git2 with vendored libgit2 approved in ADR-009)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/template-toml.md   # closest model: the LibraryStore port as built in TSK-010, layout the core expects, canonical paths
- wiki/pages/architecture/ports-and-adapters.md   # ADR-002/009 rules, current LibraryStore methods, in-memory test store
[worker]
- wiki/pages/core/library/storage-and-pins.md   # local/ section, git2 with vendored libgit2, no git binary

## Goal
The library lives in a git repository on disk, and ctxm reads a template — its `template.toml`, its linked templates
and its fragments — exactly as it was at a pinned commit, without any `git` installed (ADR-005, ADR-009).

## Acceptance criteria
```gherkin
Scenario: a template is read at a pinned commit
  Given a library repository where template "rust" changed after commit C1
  When the template is flattened through the adapter pinned to C1
  Then the result is the template as it was at C1, and fragment contents are C1's bytes

Scenario: the working tree does not leak in
  Given uncommitted changes and untracked files in the library's working tree
  When the adapter reads at the current commit
  Then it sees only committed content

Scenario: templates are listed
  Given a library with several templates
  When the templates at a commit are listed
  Then every template name in the library's `local/` section is returned, sorted

Scenario: a missing commit or repository is a clear error
  Given a path that is not a git repository, or a commit that does not exist
  When the adapter is opened
  Then the error names the path or the commit, and nothing is read

Scenario: no git needed at run time
  Given a system where the `git` binary is not on PATH
  When the adapter tests run
  Then they pass
```

## Constraints
- A new adapter crate (e.g. `crates/library-git`) implementing the core's `LibraryStore` port; the core stays free
  of git (ADR-002). Widen the port as needed (read a fragment's bytes, list templates) and keep the in-memory test
  store in step.
- `git2` with `vendored-libgit2` and default features off (no HTTPS/SSH — no OpenSSL; remotes come later), ADR-009.
  Add what the flake needs to build it (C toolchain, `pkg-config`/`cmake` only if required) and say so in
  `docs/setup.md`. Other dependencies per ADR-012.
- Library layout on disk: decide and document it (e.g. `local/templates/<name>/template.toml`,
  `local/fragments/<path>`); paths reaching the adapter are already canonical (TSK-010).
- Template identity only needs the `local/` section in 0.1; keep the "section joins identity" note for the
  subscriptions task.
- Tests build throwaway repositories with `git2` itself, not the `git` binary.

## Out of scope
- Join by copy and writing to the library (TSK-022); remotes, sync, subscriptions; symlink handling beyond refusing
  to follow a symlink out of the library (state what you do).

## Testing notes
The reviewer can run the adapter tests with `PATH` stripped of `git`.

## Release notes
ctxm reads its library from a git repository at a pinned commit, with no git installation needed.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 2). Join by copy split out to TSK-022. Can run in
  parallel with TSK-011.
- 2026-10-11: librarian references batch 9009bb0 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree), in parallel with the other task of this pair.
