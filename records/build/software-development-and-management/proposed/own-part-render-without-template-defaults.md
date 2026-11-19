---
id:
title: "Core: unapplying every template fails on an own part that uses a template's default value"
status: deferred to 0.8 (owner, 2026-11-19, "Keep for 0.7")
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-169]
scope: [crates/core/src/unapply/own.rs, crates/core/src/unapply/tests/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-169 worker]
approved_by:
---
## Goal
When no template is left, unapply keeps the own parts as plain text by rendering the own layer again
(`unapply/own.rs`), without the library (0.6's unapply never reads it). An own fragment with `render = true` that
names a variable only a template's default fills (the project has no value for it) then fails with an undefined
variable, and the whole unapply is refused: the owner cannot take ctxm out of the project. Every other plan renders
the own layer with the templates' defaults (`flatten_with_own`). The outcome wanted: such a project can be
unapplied, its own part kept as it was rendered.

## Acceptance criteria
```gherkin
Scenario: an own part using a template default survives unapplying everything
  Given a project applied from a draft with [A], A declaring `engine = "godot"`, and an own CLAUDE.md part
    rendering "{{ engine }}" with no project value for it
  When every template is unapplied
  Then CLAUDE.md keeps the own part as rendered ("godot") and nothing of ctxm is left
```

## Out of scope
- Own parts without `render`, or using project values and built-ins only (they work).

## Testing notes
- Core tests in `unapply/tests/own_layer.rs`.
