---
id: TSK-129
title: "JSON update: the same replacement plus an extra new entry is not a conflict"
status: completed
requirement: REQ-005
release: 0.5.1
milestone: 1
branch: task/TSK-129-json-same-replacement-plus-addition
depends_on: [TSK-125]
scope: [crates/core/src/json/**, crates/core/tests/vectors/**, tests/vectors/json/**, wiki/pages/core/formats/json/**]
wiki:
  - wiki/pages/core/formats/pitfalls/handler-pitfalls.md   # edit-plan and diffy traps when touching merge results
  - wiki/pages/core/history/update-and-unapply.md   # update semantics the vectors pin
  - wiki/pages/testing/probes/json-triple-probes.md   # random-triple probe, to check no wrong clean result
  - wiki/pages/testing/golden-vectors.md   # when vectors are required
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-125 reviewer
approved_by: Leader decision within ADR-020 amendment 1 ("Both sides replacing it with the same value is clean"); fixes TSK-125 criterion 2
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/json/update/README.md   # closest model: TSK-125's replacement-by-place rule, to be corrected
- wiki/pages/core/formats/json/update/conflicts.md   # how a replaced entry is marked; it must stay a conflict

[worker]
- wiki/pages/development/golden-vectors/README.md   # vector layout for the new update vectors

## Goal
When both sides replaced an array entry with the same value, and one side also added another new entry next to
it, `ctxm update` is clean (the union), not a conflict. ADR-020 amendment 1 makes only a replacement with
different values a conflict. The TSK-125 reviewer, verbatim: "with base `["a","b"]`, ours `["a","X"]` and theirs
`["a","X","Y"]`, ours replaces with `[X]` and theirs with `[X,Y]`. `same_entries` returns false, so the update
reports a conflict, while the 0.5.0 union `["a","X","Y"]` would be correct. The same happens when the user replaced
the entry the same way as the template and also appended an entry of their own." (traced by hand, not run)

## Acceptance criteria
```gherkin
Scenario: same replacement, one side adds more
  Given base ["a","b"], ours ["a","X"] and theirs ["a","X","Y"] (and the mirror case)
  When ctxm update merges them
  Then the result is ["a","X","Y"] and there is no conflict

Scenario: different replacements stay a conflict
  Given an entry replaced with A on one side and B on the other, A and B different, with or without extra entries
  When ctxm update merges them
  Then it is a conflict, as in TSK-125

Scenario: vectors and checks
  When scripts/check.sh runs
  Then golden vectors cover both scenarios, TSK-125's vectors still pass, and every check passes
```

## Constraints
- ADR-020 §5 and amendment 1; a conflict never becomes a silent clean result.
- Other formats and the apply (2-way) behave as before.

## Out of scope
- The probe (its own task); matching entries by an identity key.

## Testing notes
- Golden vectors for the update; first confirm the reviewer's trace with a vector that fails on current main.

## Release notes
- (with TSK-125) A JSON array entry replaced the same way on both sides stays clean even when one side added more.

## Log
- 2026-11-10: from the TSK-125 review suggestion 1 (non-blocking); the Leader takes it into 0.5.1 as a fix within amendment 1. Wave 3, parallel with TSK-128 (no shared files).
- 2026-11-10: librarian references set (2c6b859). Flag: the update README and conflicts.md describe the rule this task refines; in scope. Dispatched to the worker.
- 2026-11-10: submitted, commit b2d3fd4. Sent to the reviewer.
  Wiki: must-read wiki/pages/core/formats/json/update/README.md — `entries.rs` finds a replacement by place (an LCS diff per side); I changed only the "differently" test on top of it.
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a different replacement is marked at the member that holds the array, each section the whole array; the new conflict vector pins this with an extra entry.
  Wiki: must-read wiki/pages/development/golden-vectors/README.md — case folder with operation, base/ours/theirs and exactly one expected or expected-conflict file, compared byte for byte.
  Wiki: read wiki/pages/development/golden-vectors/runner.md (running only the vectors target), wiki/pages/testing/probes/json-triple-probes.md
  Wiki: updated wiki/pages/core/formats/json/update/README.md (what "differently" means after TSK-129, with the union and conflict examples)
  Wiki: saved ~5 min (json/update/README.md pointed straight at entries.rs and the replacement-by-place model)
- 2026-11-10: review round 1/3 PASS (1 nitpick: containment ignores order, so ours [A] against theirs [B,A] merges clean as a union; no identity key can tell the cases apart). Merged into main.
  Wiki: must-read wiki/pages/core/formats/json/update/README.md — a replacement is found by place, from an LCS diff per side; the change touches only the "differently" test on top of it.
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a different replacement is marked at the member that holds the array, with the whole array in each section; the new conflict vector matches this.
  Wiki: read records/design/architecture-management/ADR-020-json-merge.md (Amendment 1), .claude/rules/clean-code.md
  Wiki: saved ~5 min (json/update/README.md pointed straight at entries.rs)
