---
id: TSK-nnn
title: Creating a git library belongs to the git library adapter, not the CLI
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-027]
scope: [crates/library-git/**, crates/cli/src/library_init.rs, crates/cli/src/library_init/**, crates/cli/src/commands/library.rs, crates/cli/Cargo.toml, Cargo.lock, wiki/pages/cli/library-and-config.md, wiki/pages/core/library/storage-and-pins.md]
wiki: [wiki/pages/architecture/ports-and-adapters.md, wiki/pages/core/library/storage-and-pins.md, wiki/pages/cli/library-and-config.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-027 reviewer]
approved_by:
---
## Must read

## Goal
TSK-027's scope was `crates/cli/**`, so `ctxm library init` builds the library itself in
`crates/cli/src/library_init.rs`: it calls `git2` directly and repeats the layout (`local/templates`,
`local/fragments`), which `ctxm-library-git` also holds (`TEMPLATES`, `FRAGMENTS` in `library.rs`, `pub(crate)`).
The CLI therefore knows the library's on-disk layout and depends on `git2` itself, against ADR-002 (the CLI only
wires adapters) and the "don't repeat logic" rule: a layout change in the adapter would leave `init` creating
libraries the adapter no longer reads. The outcome wanted: the git adapter both reads and creates its libraries
from one definition of the layout, and the CLI no longer depends on `git2`.

## Acceptance criteria
```gherkin
Scenario: a created library is the layout the adapter reads
  Given no library at a location
  When `ctxm library init` runs there
  Then the library is created by the git adapter, from the same layout constants it reads with, and the CLI
    crate has no `git2` dependency
```

## Constraints
- Behaviour of `ctxm library init` stays as TSK-027 built it (refuses on anything but a missing or empty folder,
  one commit, fallback identity).
