---
id: TSK-159
title: "Core: a planned file says where each of its lines comes from"
status: working
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-159-attribution
depends_on: [TSK-154]
scope: [crates/core/src/apply/targets.rs, crates/core/src/apply/plan.rs, crates/core/src/apply/attribution*.rs, crates/core/src/apply/attribution/**, crates/core/src/apply/tests/attribution*.rs, crates/core/src/apply/tests/mod.rs, crates/core/src/handler.rs, wiki/pages/core/history/plans/attribution.md, wiki/pages/core/history/plans/README.md]
wiki:
  - wiki/pages/core/formats/merge-types.md   # which handler offers which merge type (marks work for all)
  - wiki/pages/core/formats/pitfalls/handler-pitfalls.md   # handler edit-plan traps if a handler must change
  - wiki/pages/core/formats/pitfalls/edit-plan-pitfalls.md   # offset-based plans: where a line's origin can be lost
  - wiki/pages/core/formats/markdown/merge-and-replace.md   # Markdown sections: replaced lines and their marks
  - wiki/pages/core/formats/text-and-whole-file.md   # text and whole-file handlers (own layer replaces a whole file)
  - wiki/pages/core/history/plans/update-whole.md   # the whole-project plan the marks later feed (TSK-160)
  - wiki/pages/core/history/plans/README.md   # lists plan pages; the new attribution.md is added here
  - wiki/pages/development/golden-vectors/README.md   # vectors if a handler output must stay unchanged
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/history/plans/apply-plan.md   # closest model: how an apply combines fragments per file (targets, plan)
- wiki/pages/core/library/flattening.md   # entry order, overriding, the own layer's mark and linked templates' names

[worker, reviewer]
- wiki/pages/core/formats/README.md   # the handler contract `combine` that has to carry the marks

## Goal
When core combines fragments into a file, the result says for every line which template, or the project's own layer,
it comes from, or that it was already in the file, so the CLI, the API and the web UI can show the same marks
(REQ-009 §2.4, §2.5; ADR-022 §5).

## Acceptance criteria
```gherkin
Scenario: sections from two templates and the existing file
  Given CLAUDE.md on disk with the owner's own section, and templates A and B each adding a section
  When the file is combined
  Then the owner's lines are marked as already in the file, A's lines as A, and B's lines as B

Scenario: a later fragment changes an earlier one's lines
  Given A adds a section and B replaces a line inside it
  When the file is combined
  Then the replaced line is marked as B, and A's other lines stay marked as A

Scenario: the own layer and whole-file replacement
  Given a file whose last fragment comes from the own layer and replaces the whole file
  When the file is combined
  Then every line is marked as the project's own

Scenario: marks change nothing else
  Given any library and project the existing apply and update tests use
  When they are planned
  Then planned contents, files and identifiers are unchanged

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- Works for every merge type the same way (Markdown, JSON, TOML, text, whole file); a format handler is changed only
  if marks cannot be had otherwise, and then without changing its output.
- Marks name templates by their real names and the own layer by its mark (TSK-158); a linked template's lines carry
  the linked template's name.
- No CLI, server or web change: they show the marks later (TSK-161–163).

## Out of scope
- Marks through update's three-way merge with the file on disk (TSK-160 decides them for previews).

## Testing notes
- Core tests per merge type: lines from two templates, an override, the own layer, an existing file; plus the
  existing apply and update tests unchanged.

## Release notes
- (with TSK-161) A preview shows which template each line of a file comes from.

## Log
- 2026-11-18: written by the Leader. The riskiest task of 0.7 (exploration: no origin is carried through the
  handlers today); split by format if the worker finds it too big.
- 2026-11-18: references set by the librarian (c107683a); Leader fixed a joined heading line. Recheck Must read after TSK-154 merges (apply-plan.md). Dispatch after TSK-154 merges.
- 2026-11-18: dispatched to worker (wave 5, parallel with the other wave-5 task).
