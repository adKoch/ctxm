---
id: TSK-106
title: "Core: JSON 3-way update per key and array entry"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-106-json-update
depends_on: [TSK-105]
scope: [crates/core/tests/vectors/operations.rs, tests/vectors/README.md, wiki/pages/development/golden-vectors.md, crates/core/src/json/**, tests/vectors/json/**, wiki/pages/core/formats/**, wiki/pages/core/history/**]
wiki:
  - wiki/pages/core/formats/handler-pitfalls.md   # line endings, overlapping edits (moved from Must read for the JSON page)
  - wiki/pages/core/formats/json/layout.md   # layout choices of new entries (TSK-105)
  - wiki/pages/core/formats/README.md   # lists the JSON page TSK-105 writes; read it before TSK-106's own edits
  - wiki/pages/core/formats/line-merge/README.md   # the default line-based merge a JSON side falls back to
  - wiki/pages/core/formats/markdown/update.md   # the other per-unit 3-way update
  - wiki/pages/core/history/plans/update-plan.md   # how an update plan uses a handler's merge and reports conflicts
  - wiki/pages/core/history/resolve.md   # ctxm resolve and which markers block it
  - wiki/pages/testing/probes/history/update-probes.md   # probing an update (reviewer, tester)
  - wiki/pages/core/formats/edge-shapes.md   # inputs every handler must survive
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved", plan "Approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/toml/update.md   # closest model: per key 3-way update, layout kept, line-based fallback
- wiki/pages/core/formats/line-merge/conflict-markers.md   # the shape of the conflict a merge writes, own lines, line endings
[worker, reviewer]
- wiki/pages/core/formats/json/README.md   # the JSON handler (TSK-105): parser, edit plan by byte range, layout, equality for union
[worker, tester]
- wiki/pages/development/golden-vectors.md   # base/ours/theirs vectors with expected or expected-conflict

## Goal
`ctxm update` of a `.json` file merges per key and per array entry, so a template change arrives and the project's
local edits stay; only the same key changed differently on both sides is a conflict (REQ-005 §3, ADR-020 §5).

## Acceptance criteria
```gherkin
Scenario: a template change and a local edit both stay
  Given a managed .claude/settings.json where I added my own permission locally
  And the template adds a hook in its new version
  When the project is updated
  Then the file has my permission and the new hook, and no conflict

Scenario: an array entry removed by the template
  Given the template's new version drops an array entry it added before, which I did not touch
  When the project is updated
  Then that entry is gone and my own entries stay

Scenario: the same key changed on both sides
  Given I changed "model" locally and the template changed "model" too, to another value
  When the project is updated
  Then the file is conflicted at that key with ctxm's conflict markers, and ctxm resolve can mark it done after I fix it

Scenario: layout and checks
  When an update merges cleanly
  Then key order and indentation are kept as on apply, golden vectors for these cases pass, and scripts/check.sh passes
```

## Constraints
- ADR-020 §4–5; the 3-way merge rule of ADR-004 (never silently overwrite).
- Conflict markers follow the file's line endings and sit on their own lines, as for other formats.
- An invalid side (base, ours or theirs) falls back to the line merge, as TOML does.

## Out of scope
- Unapply (TSK-107). The API, web UI and docs (TSK-108).

## Testing notes
- Golden vectors (base, ours, theirs → expected or expected-conflict) and core unit tests.

## Release notes
- `ctxm update` merges JSON files per key: your edits stay, and only a clash on the same key is a conflict.

## Log
- 2026-11-09: written by the Leader from REQ-005 and ADR-020. Wave 2, milestone 1.
- 2026-11-09: librarian batch 3e23980 set wiki: and Must read. After TSK-105 merges, add its JSON page under core/formats/ to Must read (librarian flag).
- 2026-11-09: Must read: wiki/pages/core/formats/json/README.md replaces handler-pitfalls.md (moved to wiki:), as the librarian flagged after TSK-105.
- 2026-11-09: Exception (worker, c0ba282 + 0535d13, input-required): the golden vectors need a `three-way-merge-json` operation in crates/core/tests/vectors/operations.rs (outside scope), and the operation lists in tests/vectors/README.md and wiki/pages/development/golden-vectors.md. Leader's decision: option a, scope extended by those three files (also added to TSK-107 and TSK-113 before they start). Same branch, same worker.
  Wiki: must-read wiki/pages/core/formats/toml/update.md — per-key decision (one side changed takes that side, a removal counts as a change) and the line-merge fallback when no key line can show a conflict
  Wiki: must-read wiki/pages/core/formats/line-merge/conflict-markers.md — every marker is a whole line ending in the file's first line break; each side's text stays byte for byte
  Wiki: must-read wiki/pages/core/formats/json/README.md — values compare as JSON (`same_value`); edits are planned by byte range on the untouched text
  Wiki: must-read wiki/pages/development/golden-vectors.md — "A new format adds its operations there" (`operations.rs`), which is outside this scope, hence this exception
  Wiki: also used wiki/pages/core/formats/handler-pitfalls.md (overlapping offset edits), wiki/pages/core/formats/json/layout.md, wiki/pages/core/formats/edge-shapes.md (merge_unmarked for BOM)
  Wiki: created wiki/pages/core/formats/json/update.md; updated the pages listed above
  Wiki: saved ~15 min (toml/update.md: the decision table to copy) | cost ~5 min (finding again that the vector harness is outside the scope, as in TSK-105)
- 2026-11-09: worker submission f386bfa (c0ba282, 0535d13, f386bfa); to the reviewer (round 1/3). Wiki: lines as in the exception entry above, plus: Wiki: updated … wiki/pages/development/golden-vectors.md
- 2026-11-09: review round 1/3: CHANGES REQUESTED (1 blocking: json/update.md promises that keeping one conflict section leaves valid JSON; false when a section is empty after a last member — the comma before it stays; 137 of ~820 probe conflicts). Back to the worker, review round 2/3.
  Wiki: must-read wiki/pages/core/formats/toml/update.md — a removal counts as a change, and the line merge runs when no key line can show the conflict. The JSON update follows both (removed-locally-and-changed-by-template falls back).
  Wiki: must-read wiki/pages/core/formats/line-merge/conflict-markers.md — every marker is a whole line in the file's first line ending, and resolve finds `<<<<<<< ours` as a whole line. Checked in the CRLF, LF, mixed and lone-CR probes.
  Wiki: must-read wiki/pages/core/formats/json/README.md — values compare as JSON values. Checked with escaped keys and with a reformat-only template.
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe), wiki/pages/core/formats/json/update.md, wiki/pages/core/formats/handler-pitfalls.md, agents/reviewer/json-handler-probes.md
  Wiki: saved ~10 min (working-in-worktrees.md probe crate recipe) | cost ~3 min (whether serde_json is usable offline in a probe; it is in Cargo.lock)
- 2026-11-09: worker submission round 2 3959f08 (050db12 fix: a last-member conflict takes the member before it into the block, so every section leaves valid JSON; removals sorted into file order; 3959f08 refactor); to the reviewer (round 2/3). json/update.md is at 599 words: the next change splits it.
  Wiki: must-read wiki/pages/development/golden-vectors.md — expected-conflict files are compared byte for byte, so the updated vector pins the new block exactly
  Wiki: updated wiki/pages/core/formats/json/update.md (Conflicts: the valid-JSON guarantee and how a last member keeps it; removals in the file's order)
  Wiki: saved ~5 min (json/update.md: my own conflict and fallback notes for finding the spot to change) | cost ~0 min
- 2026-11-09: review round 2/3 PASS (20,000 probe triples: every section of 1,048 conflicts parses). Non-blocking: (1) two rare comma placements still break the "any section leaves valid JSON" promise (comma at the start of the next line; comma on its own line) — no data lost; (2) json/update.md at 599/600 words. Merged into main. Leader decision: (1) → TSK-113 (fall back to the line merge when a member's comma is not on its own line, and the page's "empty section" wording); (2) the next task editing that page splits it first.
  Wiki: must-read wiki/pages/core/formats/toml/update.md — a removal counts as a change, so "template removed, user changed" is a conflict; when no key lines can show a conflict, the line merge takes over (checked that the lead's overlap cases fall back)
  Wiki: must-read wiki/pages/core/formats/line-merge/conflict-markers.md — each marker is a whole line in the file's first line ending and each side's text stays byte for byte (checked in the CRLF lead probe and with the "ours section == file" check)
  Wiki: must-read wiki/pages/core/formats/json/README.md — edits are planned by byte range on the untouched text and overlapping edits make `applied` return None (the reason the lead's overlaps fall back safely)
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe), agents/reviewer/json-handler-probes.md (round-1 probe shapes)
  Wiki: saved ~15 min (working-in-worktrees.md probe crate + json-handler-probes.md reusing round 1's probe) | cost ~0 min
