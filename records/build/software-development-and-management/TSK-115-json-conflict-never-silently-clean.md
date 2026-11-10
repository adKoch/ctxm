---
id: TSK-115
title: "Fix: a JSON conflict found per key is never turned into a clean line merge"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-115-json-conflict-never-silently-clean
depends_on: [TSK-113]
scope: [crates/core/src/json/mod.rs, crates/core/src/json/update/**, crates/core/src/json/tests/**, crates/core/src/unapply/tests/**, crates/core/tests/vectors/operations.rs, tests/vectors/json/**, tests/vectors/README.md, wiki/pages/core/formats/json/**, wiki/pages/core/formats/handler-pitfalls.md]
wiki:
  - wiki/pages/core/history/plans/unapply-restore.md   # a clean merge releases the history, a conflict holds the original
  - wiki/pages/core/formats/line-merge/conflict-markers.md   # the markers a conflict writes, each side byte for byte
  - wiki/pages/core/formats/json/README.md   # the handler shape, values compared as JSON
  - wiki/pages/core/formats/json/layout.md   # byte-range edits on the untouched text
  - wiki/pages/core/formats/toml/update.md   # the per-key decision and fallback this update copies
  - wiki/pages/development/golden-vectors.md   # the three-way-merge-json and restore-json vector operations
  - wiki/pages/development/working-in-worktrees.md   # probe crate recipe
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-107 reviewer
approved_by: standing approval (fix within ADR-004 and REQ-005 §3, Leader triage 2026-11-09)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/json/update/conflicts.md   # closest model, a page it edits: per-key decisions, the fallback and the conflict shape (TSK-113 splits it: read its pages)
- wiki/pages/core/formats/json/restore.md   # the unapply side of the same conflict, a page it edits
- wiki/pages/core/formats/handler-pitfalls.md   # the diffy 0.4 entry: a rewritten block can come out clean and drop a deletion
[reviewer]
- wiki/pages/testing/probes/json-probes.md   # the random-triple probe and the reproduction in agents/reviewer/json-silent-clean-repro/

## Goal
When the JSON update or unapply finds a per-key conflict it cannot write as markers, it falls back to the line merge
over the whole file, and that line merge can come out clean. Then the template's part silently stays (an unapply
reports success and releases the history), against ADR-004 ("conflicts are flagged, never silently resolved") and
REQ-005 §3. A conflict the per-key merge has seen must end as a conflict, never as a clean result. The reviewer's
reproduction (base, ours, theirs) is in `agents/reviewer/json-silent-clean-repro/` (nB, nO, nT); about 1 in 51,000
random clean results.

## Acceptance criteria
```gherkin
Scenario: the reproduction is a conflict
  Given the base, ours and theirs of agents/reviewer/json-silent-clean-repro/
  When they are merged by the JSON update, or the file is unapplied
  Then the result is a conflict and the unapply keeps the file and holds the original

Scenario: clean per-key results stay clean
  Given every existing JSON update and unapply vector
  When they run
  Then each gives the same result as before

Scenario: the wiki says what happens
  When I read json/restore.md and json/update/conflicts.md
  Then they say that a conflict the per-key merge cannot mark makes the whole file a conflict
```

## Constraints
- ADR-004 and ADR-020 §5–6. Data is never lost: the ours side stays byte for byte.
- TSK-113 split the update page into wiki/pages/core/formats/json/update/ (README.md, conflicts.md).

## Out of scope
- The line merge for other formats (no change to `merge_lines` itself).

## Testing notes
- A golden vector from the reproduction; core unit tests; `scripts/check.sh`.

## Release notes
- A JSON update or unapply never reports a clean result where it found a conflict it could not mark.

## Log
- 2026-11-09: written by the Leader from the TSK-107 review (finding 1 and suggestion 2): a fix within ADR-004, standing approval. After TSK-113 (shared json/ files). Librarian references before dispatch.
- 2026-11-09: librarian batch c67b4a2 set wiki: and Must read. Recheck the json/update/ path after TSK-113 splits it (librarian flag).
- 2026-11-10: paths updated after TSK-113's split (json/update/README.md, json/update/conflicts.md). Dispatched to worker (worktree) on main 9e169f1.
- 2026-11-10: worker submission fcfe1cf; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — the line-based fallback list, including "two edits overlap", which is the path the repro takes
  Wiki: must-read wiki/pages/core/formats/json/restore.md — the unapply never writes the marked text: Keep(Conflict) keeps the file and holds the original, so returning Conflicted is enough
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — the diffy 0.4 entry: a handler that falls back to merge_lines after finding its own conflict must not return the clean result
  Wiki: also used wiki/pages/core/formats/line-merge/conflict-markers.md, wiki/pages/development/golden-vectors.md
  Wiki: updated wiki/pages/core/formats/json/update/conflicts.md, wiki/pages/core/formats/json/restore.md, wiki/pages/core/formats/json/update/README.md, wiki/pages/core/formats/handler-pitfalls.md
  Wiki: saved ~10 min (handler-pitfalls.md diffy entry: it named the cause and the rule straight away)
  Proposed: records/build/software-development-and-management/proposed/toml-conflict-never-silently-clean.md
- 2026-11-10: review round 1/3 PASS (320,000 mixed-indent probe triples after the fix: 0 silent clean; pre-fix code found 2 in 50,000, also on the "ours removed, theirs changed" path). Non-blocking: (1) line-merge/conflict-markers.md lacks the whole-file conflict shape → librarian; (2) a Conflicted line merge is kept as is (the diffy pitfall could in principle touch an unmarked region; no wrong value found; on unapply nothing is written). Merged into main.
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — the line-based fallback list ("the file removed a key the new render changed", "two edits overlap"); the probe hit the first one before the fix
  Wiki: must-read wiki/pages/core/formats/json/restore.md — the unapply never writes the marked text: a Conflicted outcome becomes Keep(Conflict) and holds the original, so the unapply test checking that is enough
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — the diffy 0.4 entry: a handler falling back to merge_lines after finding its own conflict must not return the clean result
  Wiki: must-read wiki/pages/testing/probes/json-probes.md — the random-triple probe with a serde_json reference, telling the fallback from the per-key path by comparing with merge::merge_lines
  Wiki: also used wiki/pages/core/formats/line-merge/conflict-markers.md, wiki/pages/development/working-in-worktrees.md (probe crate recipe)
  Wiki: saved ~15 min (json-probes.md and working-in-worktrees.md: the probe crate recipe and the oracle design)
