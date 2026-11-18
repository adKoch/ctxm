---
id: TSK-158
title: "Core: the project's own layer flattens on top of its templates"
status: submitted
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-158-own-layer
depends_on: [TSK-151, TSK-157]
scope: [crates/core/src/library/own*.rs, crates/core/src/library/own/**, crates/core/src/library/mod.rs, crates/core/src/library/flattened.rs, crates/core/src/library/tests.rs, crates/core/src/library/tests/own_layer*.rs, wiki/pages/core/library/own-layer.md, wiki/pages/core/library/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

## Goal
Core flattens a list of templates together with a draft's own fragments as the last layer, on top of every template,
and each own entry says it comes from the project itself, so planning and previews can treat the own layer like a
template's parts (REQ-009 §2.5, §2a.7–2a.8; ADR-022 §1).

## Acceptance criteria
```gherkin
Scenario: own fragments come last
  Given templates [A, B] that both write CLAUDE.md, and an own fragment for CLAUDE.md
  When the whole with the own layer is flattened
  Then the own fragment's entry comes after A's and B's entries for CLAUDE.md

Scenario: an own file no template writes
  Given an own fragment for .claude/rules/project.md, which no template targets
  When the whole is flattened
  Then it is an entry of its own with its merge type and render flag as the draft gives them

Scenario: the own layer is told apart from templates
  Given a library with a template whose name could be mistaken for the own layer's mark
  When the whole is flattened
  Then own entries and that template's entries are told apart in every entry's source

Scenario: no own layer
  Given a list of templates and no own fragments
  When the whole is flattened
  Then the result equals flattening the list alone (TSK-151)

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- The own fragments come from the draft model (TSK-157); this task does not change how drafts are stored.
- No change to `template.toml`, to flattening without own fragments, or to apply, update, unapply, CLI or server.
- Own fragments follow the same entry rules as a template's (merge type known for the target, path rules).

## Out of scope
- Planning or applying with the own layer (TSK-160); attribution of parts inside a file (TSK-159).

## Testing notes
- Unit tests on the in-memory library store with a draft built in the test: shared target, own-only file, name
  clash with the own mark, empty own layer.

## Release notes
- (with TSK-161) A draft can add the project's own files and sections on top of its templates.

## Log
- 2026-11-18: written by the Leader.
