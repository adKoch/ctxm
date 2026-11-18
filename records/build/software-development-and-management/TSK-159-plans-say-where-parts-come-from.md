---
id: TSK-159
title: "Core: a planned file says where each of its lines comes from"
status: completed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-159-attribution
depends_on: [TSK-154]
scope: [crates/core/src/apply/targets.rs, crates/core/src/apply/plan.rs, crates/core/src/apply/plan/**, crates/core/src/apply/plan_*.rs, crates/core/src/apply/attribution*.rs, crates/core/src/apply/attribution/**, crates/core/src/apply/tests/attribution*.rs, crates/core/src/apply/tests/mod.rs, crates/core/src/handler.rs, crates/core/src/apply/mod.rs, wiki/pages/core/history/plans/attribution.md, wiki/pages/core/history/plans/README.md]
wiki:
  - wiki/pages/core/formats/merge-types.md   # which handler offers which merge type (marks work for all)
  - wiki/pages/core/formats/pitfalls/handler-pitfalls.md   # handler edit-plan traps if a handler must change
  - wiki/pages/core/formats/pitfalls/edit-plan-pitfalls.md   # offset-based plans: where a line's origin can be lost
  - wiki/pages/core/formats/markdown/merge-and-replace.md   # Markdown sections: replaced lines and their marks
  - wiki/pages/core/formats/text-and-whole-file.md   # text and whole-file handlers (own layer replaces a whole file)
  - wiki/pages/core/history/plans/update-whole.md   # the whole-project plan the marks later feed (TSK-160)
  - wiki/pages/core/history/plans/README.md   # lists plan pages; the new attribution.md is added here
  - wiki/pages/development/golden-vectors/README.md   # vectors if a handler output must stay unchanged
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-11-18: submission 47889358. Leader decision: `crates/core/src/apply/mod.rs` joins `scope:` (module declaration and re-export only; no task in flight touches it). Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — targets combine per target in template order; a new target takes its first fragment as is, which became the "all lines marked as that fragment" rule
  Wiki: must-read wiki/pages/core/library/flattening.md — own entries have `source` = OWN_LAYER "." and a winning entry's `source` is the template whose settings won, so marks use `FlatEntry::source`
  Wiki: must-read wiki/pages/core/formats/README.md — `combine` returns only bytes and warnings, so marks are worked out from before/after content instead of changing the handler contract
  Wiki: read wiki/pages/core/formats/pitfalls/handler-pitfalls.md (diffy unlimited-context alignment idiom), wiki/pages/core/formats/merge-types.md, wiki/pages/core/formats/text-and-whole-file.md (BOM and line-ending behaviour of append/prepend)
  Wiki: created wiki/pages/core/history/plans/attribution.md
  Wiki: updated wiki/pages/core/history/plans/README.md
  Wiki: saved ~10 min (handler-pitfalls.md, diffy full-alignment recipe)
- 2026-11-18: review round 1: CHANGES REQUESTED (blocking: apply/plan.rs 201 → 212 lines, over the 200-line limit without an exception comment). Sent back to the worker (review round 2/3).
  Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — a new target takes its first fragment as is; I checked that `Target::add` marks every line of such a file as that fragment's
  Wiki: must-read wiki/pages/core/library/flattening.md — `source` is the template whose settings won, and own entries have `source` = `OWN_LAYER` "."; this is behind suggestion 2 and the `is_own` check
  Wiki: must-read wiki/pages/core/formats/README.md — `combine` returns only content and warnings, and a handler warns only when it left the content unchanged (`Combined::unchanged`), so leaving the marks unchanged after a warning is correct
  Wiki: read wiki/pages/core/history/plans/attribution.md (new), wiki/pages/core/history/plans/README.md
  Wiki: also used .claude/rules/clean-code.md (§11 file length, Exceptions)
  Wiki: saved ~5 min (flattening.md, which `source` wins)
  Leader decision: a split of apply/plan.rs may use crates/core/src/apply/plan/** or crates/core/src/apply/plan_*.rs (added to scope).
- 2026-11-18: round-2 submission 917eb7dc. Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — history and write plan come from `compose_save` over the applied files; the moved records code is exactly that part
  Wiki: must-read wiki/pages/core/library/flattening.md — `source` is the template whose settings won; used for the new Limits line
  Wiki: must-read wiki/pages/core/formats/README.md — unchanged from round 1: no handler change
  Wiki: updated wiki/pages/core/history/plans/attribution.md (limit: a settings-only override marks lines with the linking template)
  Wiki: saved ~0 min | cost ~0 min
- 2026-11-18: review round 2 PASS (non-blocking: original-flag.md `covers:` should add apply/plan/records.rs — for the librarian). Merged 0557a10d; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/plans/apply-plan.md — history and write plan come from `compose_save` over the applied files; I checked that the moved code still feeds `compose` unchanged
  Wiki: must-read wiki/pages/core/library/flattening.md — `source` is the template whose settings won; the new Limits line in attribution.md states this correctly
  Wiki: must-read wiki/pages/core/formats/README.md — the handler contract is untouched in this round
  Wiki: read wiki/pages/core/history/plans/attribution.md, wiki/pages/core/history/plans/original-flag.md
  Wiki: also used .claude/rules/clean-code.md (§11, 200-line file limit)
  Wiki: saved ~0 min | cost ~2 min (which wiki pages cover the moved functions)
