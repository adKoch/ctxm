---
id: TSK-119
title: "A TOML conflict found per key is never turned into a clean line merge"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-119-toml-conflict-never-silently-clean
depends_on: []
scope: [crates/core/tests/vectors/operations.rs, tests/vectors/README.md, wiki/pages/core/formats/handler-pitfalls.md, crates/core/src/toml/three_way.rs, crates/core/src/toml/conflict.rs, crates/core/src/toml/mod.rs, crates/core/src/toml/tests/**, tests/vectors/toml/**, wiki/pages/core/formats/toml/**]
wiki:
  - wiki/pages/core/formats/line-merge/conflict-markers.md   # the markers and the whole-file conflict shape TSK-115 added
  - wiki/pages/core/formats/line-merge/marker-line-endings.md   # the TOML block takes the file's line ending; a whole-file conflict must too
  - wiki/pages/core/formats/toml/README.md   # the handler shape; a page it may edit
  - wiki/pages/development/golden-vectors.md   # the three-way-merge vector operations and case layout
  - wiki/pages/development/working-in-worktrees.md   # the probe crate recipe
  - wiki/pages/core/formats/edge-shapes.md   # TOML dotted keys, CRLF and BOM inputs to try
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-115 worker
approved_by: adam koc (chat, 2026-11-10 — "Yes, in 0.5")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/json/update/conflicts.md   # closest model, the same fix for JSON: a conflict found per key stays a conflict
- wiki/pages/core/formats/toml/update.md   # the TOML per-key merge and its line-based fallback, a page it edits
- wiki/pages/core/formats/handler-pitfalls.md   # the diffy 0.4 entry: a rewritten block can come out clean and drop a deletion
[worker, reviewer]
- wiki/pages/testing/probes/json-triple-probes.md   # the random-triple probe to copy for a reproduction; its source is named there

## Goal
The TOML update has the shape TSK-115 fixed for JSON: when its per-key merge finds a conflict it cannot mark
(`Conflicts::gave_up` in `crates/core/src/toml/conflict.rs`), `toml::three_way::merge` returns `None` and
`toml/mod.rs` falls back to `merge_lines` over the whole file. `diffy` can merge such a file clean and drop a side's
deletion (`wiki/pages/core/formats/handler-pitfalls.md`, `diffy` 0.4), so a conflict the TOML merge saw can end as a
clean update, against ADR-004. No reproduction was searched for; a random-triple probe like the JSON one
(`wiki/pages/testing/probes/json-triple-probes.md`) would show whether it happens. A conflict the per-key merge has seen
should end as a conflict, as JSON now does (`wiki/pages/core/formats/json/update/conflicts.md`).

## Acceptance criteria
```gherkin
Scenario: an unmarkable TOML conflict is never clean
  Given a base, ours and theirs whose TOML per-key merge finds a conflict it cannot mark
  When they are merged by the TOML update
  Then the result is a conflict, ours byte for byte inside it
```

## Out of scope
- `merge_lines` itself.

## Constraints
- ADR-004; ours stays byte for byte inside the conflict. Every existing TOML vector keeps its result.

## Testing notes
- A random-triple probe like the JSON one (wiki testing/probes/json-triple-probes.md) to find a reproduction; a golden vector from it; core unit tests.

## Release notes
- A TOML update never reports a clean result where it found a conflict it could not mark.

## Log
- 2026-11-10: written by the Leader from proposed/toml-conflict-never-silently-clean.md after the owner's "Yes, in 0.5". Librarian references before dispatch.
- 2026-11-10: librarian batch a1e19d1 set wiki: and Must read; probe page path updated to json-triple-probes.md (librarian flag); the probe source is in agents/librarian/probes/json-random-triple/. Dispatched to worker (worktree).
- 2026-11-10: worker submission 910622a; to the reviewer (round 1/3). Reproduction found: before the fix 174 per 50,000 random triples were clean results hiding a conflict; after, 0 in 200,000.
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a clean line merge after a conflict was found becomes one whole-file conflict, ours byte for byte, a side without a final break gets the file's line ending before the next marker; a conflicted line merge is kept
  Wiki: must-read wiki/pages/core/formats/toml/update.md — a conflict involving a table or array of tables (no key line shows it) falls back to the line-based 3-way merge
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — diffy 0.4 can merge a rewritten block clean and drop the other side's deletion
  Wiki: must-read wiki/pages/testing/probes/json-triple-probes.md — the probe recipe and source (agents/librarian/probes/json-random-triple/); compare with merge::merge_lines to tell the fallback from the per-key path, rather than a shape check
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe, one command per shell call)
  Wiki: created wiki/pages/testing/probes/toml-triple-probes.md
  Wiki: updated wiki/pages/core/formats/toml/update.md, wiki/pages/core/formats/handler-pitfalls.md, wiki/pages/testing/probes/README.md
  Wiki: saved ~15 min (json-triple-probes.md: copying the probe and comparing with merge_lines)
  Proposed: records/build/software-development-and-management/proposed/toml-table-compare-skips-sub-tables.md
  Proposed: records/build/software-development-and-management/proposed/shared-whole-file-conflict.md
- 2026-11-10: review round 1/3 PASS (seed 3, 50,000 triples: 0 silent clean via lines). Non-blocking: (1) whole-file conflict repeats JSON's (marked; proposed/shared-whole-file-conflict.md); (2) the per-key path still loses a sub-table (proposed/toml-table-compare-skips-sub-tables.md, to the owner) and case #307 lost whitespace when the other side's item was taken (`env= {`, `[model ]`; ADR-006) → proposed/toml-taken-item-loses-whitespace.md. Merged into main.
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — when a conflict was found and the line merge comes out clean, the whole file becomes one conflict, ours byte for byte, and a conflicted line merge is kept; checked the TOML copy against `json/update/fallback.rs`
  Wiki: must-read wiki/pages/core/formats/toml/update.md — a conflict on a table or array of tables (no key line shows it) falls back to the line merge; the new paragraph matches the code
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — diffy 0.4 can merge a rewritten block clean and drop the other side's deletion; the new vector shows it (`merge_lines` gives Clean(ours))
  Wiki: must-read wiki/pages/testing/probes/json-triple-probes.md — tell the fallback from the per-key path by comparing with `merge::merge_lines`, not by a shape check; used to read the `*_via_lines` counts
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe), wiki/pages/testing/probes/toml-triple-probes.md (new, followed as written; it worked)
  Wiki: saved ~15 min (toml-triple-probes.md + working-in-worktrees.md: the probe ran first time)
