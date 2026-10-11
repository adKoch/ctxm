---
id: TSK-010
title: Library model — template.toml, flattening with join by link, preview of the result
status: submitted
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-010-library-model
depends_on: [TSK-005]
scope: [Cargo.toml, Cargo.lock, crates/core/Cargo.toml, crates/core/src/lib.rs, crates/core/src/library/**, tests/fixtures/library/**, wiki/pages/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 2)
---
## Must read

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
