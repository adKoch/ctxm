---
id: TSK-120
title: "A TOML table whose sub-tables changed is not taken for unchanged"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-120-toml-sub-table-change-kept
depends_on: []
scope: [crates/core/src/toml/items.rs, crates/core/src/toml/three_way.rs, crates/core/src/toml/tests/**, tests/vectors/toml/**, crates/core/tests/vectors/operations.rs, tests/vectors/README.md, wiki/pages/core/formats/toml/**, wiki/pages/testing/probes/toml-triple-probes.md]
wiki:
  - wiki/pages/core/formats/toml/README.md   # tables, dotted keys and inline tables: what a table is to the handler
  - wiki/pages/core/formats/pitfalls/handler-pitfalls.md   # `toml_edit` traps (how an `Item` renders, dotted keys)
  - wiki/pages/core/formats/pitfalls/edge-shapes.md   # TOML key and table shapes every handler must survive
  - wiki/pages/development/working-in-worktrees.md   # the probe crate recipe (copy, Cargo.lock, offline)
  - wiki/pages/testing/golden-vectors.md   # what a vector case holds and which cases are worth having
  - wiki/pages/core/formats/json/update/conflicts.md   # the JSON update's "never silently clean" fix, for comparison
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-119 worker
approved_by: adam koc (chat, 2026-11-10 — "Yes, in 0.5")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/toml/update.md   # closest model (TSK-119): per-key merge, conflicts, the whole-file conflict
- wiki/pages/testing/probes/toml-triple-probes.md   # the random-triple probe: source, counters, noise, open findings
- wiki/pages/development/golden-vectors.md   # how a vector is added and run

## Goal
The TOML per-key update can end clean while dropping one side's change to a table (against ADR-004). Found with the
TOML random-triple probe of TSK-119 (`wiki/pages/testing/probes/toml-triple-probes.md`): after TSK-119, about 1 in
200 random triples still ends clean where a value-based reference 3-way sees a conflict, all on the per-key path, not
the line fallback. Smallest form:

- base `x = 0\n\n[b]\ndeps = 0\n`, ours `x = 0\n` (the user removed `[b]`), theirs
  `x = 0\n\n[b]\ndeps = 0\n\n[b.c]\nm = 1\n` (the new render added `[b.c]`)
- `TomlHandler::merge` gives `Clean("x = 0\n")`: the new `[b.c]` is lost without a conflict (the line merge of the
  same files conflicts).

It looks like the comparison of two versions of a table (`items::fingerprint`, used by `three_way::decide`) does not
see the table's sub-tables or arrays of tables, so a table counts as unchanged when only those changed; the same
shape shows where one side writes a table inline and the other as `[header]` sections. Outcome wanted: a table
changed on both sides (a removal counts) ends as a conflict, never as a clean update that drops a side's change.

## Acceptance criteria
```gherkin
Scenario: a table the new render extended and the file removed is a conflict
  Given a base with a table, ours without it, and theirs with a new sub-table in it
  When they are merged by the TOML update
  Then the result is a conflict, ours byte for byte inside it

Scenario: no random triple loses a change
  Given the TOML random-triple probe of TSK-119
  When it runs over at least 50,000 triples
  Then no result is clean where the value-based reference sees a conflict (a style-only difference, inline vs header, is not data loss)
```

## Constraints
- ADR-004, ADR-006. Every existing TOML vector keeps its result.

## Out of scope
- Whitespace lost in an item taken from the other side (proposed/toml-taken-item-loses-whitespace.md).
- The shared whole-file conflict writer (TSK-121).

## Testing notes
- The TOML random-triple probe (described in `wiki/pages/testing/probes/toml-triple-probes.md`) counts
  `silent_clean` and `wrong_clean`; a golden vector for the smallest form; core unit tests.

## Release notes
- A TOML update no longer drops a sub-table one side changed when the other side changed its table.

## Log
- 2026-11-10: written by the Leader from proposed/toml-table-compare-skips-sub-tables.md after the owner's "Yes, in 0.5". Scope adds the vector harness and the probe page. Librarian references before dispatch.
- 2026-11-10: librarian batch 1a6733c set wiki: and Must read. Dispatched to worker (worktree).
- 2026-11-10: worker submission 5f051f5; to the reviewer (round 1/3). Probe seed 3, 50,000: silent_clean 0, wrong_clean 7 (before 254 and 141); the remaining shape is an emptied dotted table that vanishes (filed). Scenario 1 ends as the conflicted line merge (kept as is per the TSK-119 rule), not a whole-file conflict; taking ours gives ours byte for byte.
  Wiki: must-read wiki/pages/core/formats/toml/update.md — a conflict on a table cannot be marked per key, so the per-key merge gives up and a conflicted line merge is kept as it is (this is why scenario 1 ends as a line conflict)
  Wiki: must-read wiki/pages/testing/probes/toml-triple-probes.md — source in agents/worker/probes/toml-random-triple/, args are seed and count, and it counts silent_clean and wrong_clean; I ran it with these settings
  Wiki: must-read wiki/pages/development/golden-vectors.md — a case folder holds an operation file `three-way-merge-toml`, base/ours/theirs and exactly one `expected-conflict`, compared byte for byte
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe: copy into tmp-task with Cargo.lock, nix develop with its own CARGO_TARGET_DIR, --offline)
  Wiki: updated wiki/pages/core/formats/toml/update.md (tables are compared with their sub-tables; tests and vector named)
  Wiki: updated wiki/pages/testing/probes/toml-triple-probes.md (sub-table finding marked fixed; counts after TSK-120; the remaining wrong_clean shape; the probe prints only the first 3 WRONG CLEAN cases)
  Wiki: saved ~10 min (testing/probes/toml-triple-probes.md: the probe was ready to run)
  Wiki: cost ~5 min (how toml_edit displays Table and ArrayOfTables: read in the toml_edit 0.22.27 registry source, now noted in update.md)
  Proposed: records/build/software-development-and-management/proposed/toml-emptied-dotted-table-vanishes.md
- 2026-11-10: review round 1/3 PASS (scripts/check.sh ok; probe re-run seed 3, 50,000: silent_clean 0, wrong_clean 7, all the filed emptied-dotted-table shape). Non-blocking: (1) scenario 1 ends as the conflicted line merge, not a whole-file conflict — Leader: within the criterion as meant (a conflict, taking ours gives ours byte for byte; TSK-119 rule kept); (2) items.rs:30 a comment-only change in a sub-table of a removed table is now a conflict, while update.md says comment-only changes in the new render are dropped — for the librarian / TSK-122; (3) source proposed item closed by the Leader. Merged into main.
  Wiki: must-read wiki/pages/core/formats/toml/update.md — a conflict on a table cannot be marked per key, so the per-key merge gives up and a conflicted line merge is kept as it is (used to check Scenario 1's expected bytes)
  Wiki: must-read wiki/pages/testing/probes/toml-triple-probes.md — `silent_clean` is a clean result where the reference sees a conflict, `wrong_clean` is a clean result with another value (used to read Scenario 2 as silent_clean=0 and to re-run the probe)
  Wiki: must-read wiki/pages/development/golden-vectors.md — a case holds `operation`, base/ours/theirs and exactly one `expected-conflict`, compared byte for byte (checked the new case folder)
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe), .claude/rules/clean-code.md
  Wiki: saved ~10 min (testing/probes/toml-triple-probes.md: the probe ran as described)
