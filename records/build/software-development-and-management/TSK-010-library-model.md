---
id: TSK-010
title: Library model — template.toml, flattening with join by link, preview of the result
status: working
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-010-library-model
depends_on: [TSK-005]
scope: [Cargo.toml, Cargo.lock, crates/core/Cargo.toml, crates/core/src/lib.rs, crates/core/src/library/**, tests/fixtures/library/**, wiki/pages/**]
wiki:
  - wiki/pages/core/formats/README.md   # merge type names each handler supports (ADR-011 validation)
  - wiki/pages/core/rendering/README.md   # variable precedence; the result carries variables, TSK-011 renders
  - wiki/pages/core/library/storage-and-pins.md   # what the git adapter (TSK-012) reads; the format must fit it
  - wiki/pages/architecture/workspace.md   # new dependencies serde and toml (ADR-012)
  - wiki/pages/development/wiki-pages.md   # writing the template.toml format page with its example
  - wiki/pages/development/working-in-worktrees.md   # shell limits; merging Cargo.lock with parallel tasks
  - wiki/pages/glossary/library-terms.md   # template, fragment, link, flattened result
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 2)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/joining.md   # link rules: cycles refused, diamond once, own entries override; flattened preview
- wiki/pages/core/library/templates.md   # what template.toml holds, merge types, target-path rules
[worker]
- wiki/pages/architecture/ports-and-adapters.md   # the library is read through a port; in-memory test implementation
- wiki/pages/development/rust-workspace.md   # crate layout, workspace dependencies, clean-code rules

## Goal
A template is defined in a `template.toml` and can link other templates; the core turns it into one ordered list of
"fragment → target path with merge type" entries (the flattened result) that apply and the web UI preview can use,
and refuses broken or unsafe templates before anything is written (ADR-003, ADR-011, ADR-008).

## Acceptance criteria
```gherkin
Scenario: a template flattens to its fragments in order
  Given a template.toml listing three fragments, each with a target path and a merge type
  When the template is flattened
  Then the result lists the three entries in the template's order, each with its fragment, target, merge type and source template

Scenario: a linked template is included in place, and own entries override it
  Given template B linking template A, and B having its own entry for a fragment and target A also has
  When B is flattened
  Then A's entries appear where the link is, and the shared entry appears once with B's settings

Scenario: a template reached twice is included once
  Given template D linking B and C, which both link A
  When D is flattened
  Then A's entries appear once, at the first place A is reached

Scenario: a link cycle is refused
  Given template A linking B and B linking A
  When A is flattened
  Then an error names the cycle and nothing is returned

Scenario: a broken or unsafe template is refused before anything is written
  Given a template whose entry names a missing fragment, an unknown merge type, or a target path that is absolute or leaves the project
  When it is flattened
  Then an error names the template, the entry and the reason
```

## Constraints
- Pure core: the library is read through a port (ADR-002); tests use an in-memory implementation that is not product
  code (test support only). The git adapter comes in TSK-012.
- Variables are declared in `template.toml` (defaults) and carried in the flattened result; rendering is TSK-011.
- Merge type names and defaults per ADR-011; a missing merge type stays "none" (the handler default applies).
- Join by copy (with `forked-from`) is TSK-012, not here; the `template.toml` format must leave room for it.
- Dependencies per ADR-012 (`serde` + `toml` were already listed in the v0.1 plan).
- Document the `template.toml` format in the wiki with a complete example.

## Out of scope
- Rendering (TSK-011), the git library (TSK-012), writing into projects (TSK-013+).

## Testing notes
Fixture libraries under `tests/fixtures/library/` with real-shaped templates: a base Claude workflow template, a Rust
template linking it, and a game template linking both (the diamond).

## Release notes
Templates are defined in template.toml, can link other templates, and flatten to an ordered, checked list.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 2, wave 2).
- 2026-10-11: librarian references batch 60d2848 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree), in parallel with the other wave-2 task (no shared files).
