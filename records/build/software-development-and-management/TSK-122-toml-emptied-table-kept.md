---
id: TSK-122
title: "TOML update: a table the new render emptied stays a table"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-122-toml-emptied-table-kept
depends_on: [TSK-120]
scope: [crates/core/src/toml/three_way.rs, crates/core/src/toml/items.rs, crates/core/src/toml/tests/**, tests/vectors/toml/**, crates/core/tests/vectors/operations.rs, tests/vectors/README.md, wiki/pages/core/formats/toml/**, wiki/pages/testing/probes/toml-triple-probes.md]
wiki:
  - wiki/pages/core/formats/pitfalls/handler-pitfalls.md   # toml_edit dotted keys and how an empty Table renders
  - wiki/pages/development/golden-vectors.md   # the case folder for the smallest-form vector, and the vector harness file
  - wiki/pages/core/formats/line-merge/conflict-markers.md   # only if the fix touches how a conflict is marked
  - wiki/pages/development/working-in-worktrees.md   # probe crate recipe for the 50,000-triple run
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-120 worker
approved_by: adam koc (chat, 2026-11-10 — "Fix in 0.5")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/toml/update.md   # closest model (TSK-120 added the sub-table comparison in the same code); the page this task edits
- wiki/pages/testing/probes/toml-triple-probes.md   # how to run the probe, the counts and the wrong_clean shape to confirm gone

[worker, reviewer]
- wiki/pages/core/formats/pitfalls/handler-pitfalls.md   # dotted keys and an empty Table render in toml_edit

## Goal
The TOML random-triple probe (wiki testing/probes/toml-triple-probes.md), after TSK-120, still counts about 1 in 7,000
triples `wrong_clean` (seed 3, 50,000 triples: 7; seeds 7 and 11, 100,000 each: 16 and 12), all of one shape: the
file writes a table as dotted keys (`b.deps = 3`), the new render removes the table's last key but keeps the table
(`[b]` with nothing in it). The update ends clean with `b` gone from the file: the new render's empty table is lost
(the reference value is `b = {}`, the result has no `b`). Smallest form: base `c.env = "s2"\n`, ours the same,
theirs `[c]\n` → `Clean("")`. No conflict is hidden, but the result differs from what the new render asked for.
Outcome wanted: a table the new render keeps, even empty, is still in the file after the update.

## Acceptance criteria
```gherkin
Scenario: an emptied table the file writes as dotted keys is kept
  Given a base and ours with `c.env = "s2"`, and theirs with an empty `[c]`
  When they are merged by the TOML update
  Then the result still has the table `c`

Scenario: no random triple ends clean with another value
  Given the TOML random-triple probe
  When it runs over at least 50,000 triples
  Then silent_clean stays 0 and no wrong_clean case has this shape
```

## Constraints
- ADR-004, ADR-006. Every existing TOML vector keeps its result.

## Out of scope
- Whitespace lost in an item taken from the other side (proposed/toml-taken-item-loses-whitespace.md, a later release).

## Testing notes
- A golden vector for the smallest form; core unit tests; the probe as described in the wiki page above.

## Release notes
- A TOML update keeps a table the template now leaves empty, instead of dropping it.

## Log
- 2026-11-10: written by the Leader from proposed/toml-emptied-dotted-table-vanishes.md after the owner's "Fix in 0.5". Scope adds items.rs, the vector harness and the probe page. Librarian references before dispatch.
- 2026-11-10: librarian batch 508eb0e set wiki: and Must read (toml/update.md comment wording fixed by the librarian). Dispatched to worker (worktree). The librarian repeated the probe-home layout proposal; the owner already declined it ("Leave as is").
- 2026-11-10: worker submission 2b95f90; to the reviewer (round 1/3). Probe seed 3 50,000, seeds 7 and 11 100,000: silent_clean 0, wrong_clean 0. One line added to handler-pitfalls.md (outside scope; the worker cites the description rule) — for the reviewer. The proposed item was already closed (became TSK-122).
  Wiki: must-read wiki/pages/core/formats/toml/update.md — merge_child merges tables both sides keep key by key (TSK-120's sub-table comparison is in the same code); the fix goes in at that point
  Wiki: must-read wiki/pages/testing/probes/toml-triple-probes.md — the copy recipe and the 7/16/12 wrong_clean baseline, which I ran again to confirm the shape is gone
  Wiki: must-read wiki/pages/core/formats/pitfalls/handler-pitfalls.md — the key the merge sees in a dotted table is only the last segment; table rendering in toml_edit
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe, run from inside nix develop)
  Wiki: updated wiki/pages/core/formats/toml/update.md (an emptied table is kept as [header], vector name), wiki/pages/testing/probes/toml-triple-probes.md (after-TSK-122 counts), wiki/pages/core/formats/pitfalls/handler-pitfalls.md (an empty dotted or implicit Table writes nothing)
  Wiki: saved ~10 min (toml-triple-probes.md: the probe's arguments and the copy recipe)
- 2026-11-10: review round 1/3 PASS (scripts/check.sh ok; probe seed 3, 50,000: all counts 0; edge cases: nested dotted table gets `[a.c]` inside `a`, CRLF kept, a conflict inside stays). Non-blocking: toml-triple-probes.md:40 is 161 columns (librarian); the proposed item was already closed. Reviewer note for the librarian: agents/reviewer/toml-probe-vector-mode-edge-cases.md. Merged into main.
  Wiki: must-read wiki/pages/core/formats/toml/update.md — `merge_child` merges tables both sides keep key by key (TSK-120's sub-table comparison); I used it to confirm the fix only affects tables both sides keep
  Wiki: must-read wiki/pages/testing/probes/toml-triple-probes.md — the copy recipe, VECTOR mode and the 7/16/12 wrong_clean baseline; I used them to run seed 3 with 50,000 triples and the hand-made edge cases
  Wiki: must-read wiki/pages/core/formats/pitfalls/handler-pitfalls.md — the key the merge sees in a dotted table is only its last segment, and how toml_edit renders tables; I used them to judge where the empty header is placed
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe, own CARGO_TARGET_DIR)
  Wiki: saved ~10 min (toml-triple-probes.md: VECTOR mode let me check edge cases without editing the worktree)
