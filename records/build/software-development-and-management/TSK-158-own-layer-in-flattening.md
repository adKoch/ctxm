---
id: TSK-158
title: "Core: the project's own layer flattens on top of its templates"
status: completed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-158-own-layer
depends_on: [TSK-151, TSK-157]
scope: [crates/core/src/library/own*.rs, crates/core/src/library/own/**, crates/core/src/library/mod.rs, crates/core/src/library/flattened.rs, crates/core/src/library/tests.rs, crates/core/src/library/tests/own_layer*.rs, wiki/pages/core/library/flattening.md, wiki/pages/core/library/README.md]
wiki:
  - wiki/pages/core/library/templates.md   # entry rules an own fragment follows: merge type known for the target, path rules
  - wiki/pages/core/library/joining.md   # how the flattened result and preview are used by callers
  - wiki/pages/core/library/template-toml.md   # a template entry's fields (merge type, render) to match on an own entry
  - wiki/pages/core/library/README.md   # index to update; core/library has 10 items, so the new page needs a sub-folder or a merge
  - wiki/pages/core/library/lineage.md   # another walk over flattened sources: check it still reads `source` right
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/flattening.md   # closest model: flatten_list, entry identity, settle and `source` that the own layer extends
- wiki/pages/core/history/ctxm-folder/draft.md   # the own fragments this task flattens: OwnFragment fields, validation, the draft owns storage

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
- 2026-11-18: references set by the librarian (f96599bf). Leader: own-layer.md replaced by flattening.md in scope (core/library is full at 10 items; flattening.md has room). Dispatched to worker (wave 3, parallel with TSK-165).
- 2026-11-18: submission 0d600af2. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/library/flattening.md — entries settle by (fragment, target), and an own entry beats a linked one while keeping the first position. That is why own-layer entries skip settle: otherwise they would take a template entry's position.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — OwnFragment { target, merge_type: Option<MergeType>, render, content }, with content at own_fragment_path(target). I used that path as the own entry's fragment.
  Wiki: read wiki/pages/core/library/templates.md, wiki/pages/core/library/README.md, wiki/pages/core/library/lineage.md (lineage does not read FlatEntry.source; nothing to change)
  Wiki: updated wiki/pages/core/library/flattening.md (new section "The project's own layer"; covers adds own.rs), wiki/pages/core/library/README.md (index row)
  Wiki: saved ~10 min (flattening.md: the settle rules showed at once why own entries must stay out of settle)
- 2026-11-18: review round 1 PASS (non-blocking: joining.md does not say own entries print as `from .`; one refusal test accepts either error). Merged b9c14a8e; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/library/flattening.md — overrides settle by (fragment, target) in `settle`; I checked that own entries are appended after it, so no template entry moves or loses its settings.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — `Draft::validate` already refuses case-insensitive duplicate targets and `.ctxm/` targets, so the exact-match uniqueness check in own.rs is enough.
  Wiki: also used wiki/pages/core/library/templates.md (ADR-011: merge type support is checked before writing, not at flattening), wiki/pages/architecture/workspace.md (core depends on no adapters)
  Wiki: saved ~5 min (draft.md: its Checks section settled at once which own-target checks belong to the draft)
