---
id: TSK-nnn
title: The rust-workspace wiki page lists only core and cli as workspace members
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-012]
scope: [wiki/pages/development/rust-workspace.md]
wiki: [wiki/pages/development/rust-workspace.md, wiki/pages/architecture/workspace.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-012 worker, TSK-012 reviewer]
approved_by:
---
## Must read

## Goal
`wiki/pages/development/rust-workspace.md` ("Structure") says the members today are `crates/core` and `crates/cli`.
After TSK-012 the root `Cargo.toml` also has `crates/library-git` (package `ctxm-library-git`, the git library
adapter on `git2`), and `tests/e2e` was already a member. TSK-012's scope did not include `wiki/pages/development/`,
so the page was left stale. An agent adding the next crate reads a member list that does not match `Cargo.toml`.
The outcome wanted: the page's member list matches the workspace and points to `../architecture/workspace.md` for
adapter placement.

## Acceptance criteria
```gherkin
Scenario: the member list matches the workspace
  Given the root Cargo.toml after TSK-012
  When rust-workspace.md is read
  Then every workspace member is named, including crates/library-git and tests/e2e
```
