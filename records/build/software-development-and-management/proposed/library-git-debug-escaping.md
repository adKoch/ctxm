---
id: TSK-nnn
title: Library-git error messages escape library paths with Debug, not the core's escaping function
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-029]
scope: [crates/library-git/src/error.rs, crates/library-git/src/create.rs, crates/library-git/src/tree.rs, crates/library-git/src/library.rs, crates/library-git/src/placement.rs, crates/library-git/src/workdir.rs, crates/core/src/library/copy/fragments.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-029 reviewer]
approved_by:
---
## Goal
TSK-029 made the core's `ctxm_core::library::escaped` the one escaping function for template-supplied text
(ADR-014 §4). Several error messages still escape names and paths that come from library content with Rust's
`{:?}`, not with that function:
- `crates/library-git/src/tree.rs:33, 120, 133, 140`
- `crates/library-git/src/library.rs:100`
- `crates/library-git/src/placement.rs:86`
- `crates/library-git/src/workdir.rs:41`
- `crates/library-git/src/error.rs` and `crates/library-git/src/create.rs`, which document `{:?}` as their escaping
- `crates/core/src/library/copy/fragments.rs:76`

For `&str`, on rustc 1.95, the output is the same as `escaped` inside the quotes. It differs for `Path` values that
are not UTF-8, which Debug prints as `\xNN`. A change to the grammar in one place would not reach these messages.

The outcome wanted: every message that prints library-supplied names follows the one grammar documented in
`docs/cli.md`, or the wiki says why a path that is not UTF-8 keeps its Debug form.

## Acceptance criteria
```gherkin
Scenario: a library path in an error message follows the documented escape grammar
  Given a library file whose name holds an apostrophe and a control character
  When an error message names it
  Then the name is escaped as docs/cli.md describes
```

## Out of scope
- Changing the grammar itself.
