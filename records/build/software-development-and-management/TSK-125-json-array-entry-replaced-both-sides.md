---
id: TSK-125
title: "JSON update: an array entry replaced differently on both sides is a conflict"
status: completed
requirement: REQ-005
release: 0.5.1
milestone: 1
branch: task/TSK-125-json-array-entry-conflict
depends_on: [TSK-124]
scope: [crates/core/src/json/**, crates/core/tests/vectors/**, tests/vectors/json/**, tests/vectors/README.md, tests/e2e/tests/cli_json_journey.rs, wiki/pages/core/formats/json/**, wiki/pages/core/formats/merge-types.md]
wiki:
  - wiki/pages/core/formats/json/restore.md   # the unapply uses the update's merge: check it stays right for entries
  - wiki/pages/core/formats/merge-types.md   # what each merge type says about arrays and conflicts
  - wiki/pages/testing/probes/json-triple-probes.md   # the random-triple probe that must stay clean
  - wiki/pages/testing/probes/json-probes.md   # JSON shapes already probed
  - wiki/pages/development/golden-vectors/README.md   # how to add vectors and run them
  - wiki/pages/core/formats/json/README.md   # entry comparison as whole JSON values
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - Leader (2026-11-10, owner's install smoke test of v0.5.0)
approved_by: adam koc (chat, 2026-11-10 — "Fix in 0.5.1")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/json/update/README.md   # the update's per-entry rules as built (states arrays never conflict: now changes)
- wiki/pages/core/formats/json/update/conflicts.md   # how a conflict is reported and marked
[worker, reviewer]
- wiki/pages/testing/probes/json-triple-probes.md   # the random-triple probe the criteria require to stay clean

## Goal
On `ctxm update`, when one array entry is replaced by the project with one value and by the template with a
different one, the file is reported as a conflict instead of keeping both new entries (ADR-020 amendment 1). For
`.claude/settings.json` hooks this stops two versions of one hook from both ending up in the file and both running.

Observed on v0.5.0: Stop hook `[{"hooks":[{"type":"command","command":"echo finished"}]}]` on both sides; the project
changed it to `echo mine`, the template to `echo theirs`; `ctxm update` → clean, and `Stop` holds both entries.

## Acceptance criteria
```gherkin
Scenario: the same entry replaced differently on both sides
  Given an array entry E in the base, the project and the template
  And the project replaced E with A, and the template replaced E with B (A differs from B)
  When ctxm update runs
  Then the file is marked CONFLICT, ctxm status says conflicted, and ctxm resolve works as for other conflicts

Scenario: replaced the same way on both sides
  Given both sides replaced E with the same value A
  When ctxm update runs
  Then the array holds A once and there is no conflict

Scenario: one-sided changes stay clean
  Given only one side replaced, removed or added entries in an array, or both sides only added different entries
  When ctxm update runs
  Then the result is as in 0.5.0: clean, union of additions, one side's removal taken

Scenario: vectors and checks
  When scripts/check.sh runs
  Then golden vectors in tests/vectors/json/ cover the scenarios above, the JSON random-triple probe still gives no
  wrong or hidden-conflict result, and every check passes
```

## Constraints
- ADR-020 §5 and amendment 1 are the rule; ADR-002.
- A conflict never becomes a silent clean result (the 0.5 merge-safety rule).
- `json-merge` and `json-override` apply (2-way) behave as before; this is about the 3-way update.
- Other formats behave exactly as before.

## Out of scope
- Matching array entries by an identity key (e.g. a hook's `matcher`); entries are compared as whole JSON values.
- Unapply (TSK-124).

## Testing notes
- Reproduce with the CLI in a temporary HOME (the hook case above); golden vectors for the update operation;
  `scripts/check.sh`; the JSON random-triple probe (agents/librarian/probes/json-random-triple).

## Release notes
- `ctxm update` shows a conflict when the project and the template change the same JSON array entry differently,
  instead of keeping both.

## Log
- 2026-11-10: written from proposed/json-array-entry-edited-both-sides.md; owner "Fix in 0.5.1".
- 2026-11-10: librarian references set (531ee1f). Flag: wiki/pages/core/formats/json/update/README.md line 21 says "arrays never conflict"; false after ADR-020 amendment 1; in this task's scope.
- 2026-11-10: TSK-124 merged; dispatched to the worker.
- 2026-11-10: submitted, commit 2930e2d. Sent to the reviewer.
  Wiki: must-read wiki/pages/core/formats/json/update/README.md — it said "arrays never conflict" (entries compared as whole values, dropped entries go, new ones appended); I changed that bullet and added the replacement rule.
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a conflict is marked at the member's lines, or the whole file merges by lines and stays a conflict; I reused this unchanged for array members and root arrays.
  Wiki: must-read wiki/pages/testing/probes/json-triple-probes.md — the probe is copied to agents/<role>/tmp-task/probe/ and run in release with args seed and count; I used this, and amended the copy's reference and mutations.
  Wiki: read wiki/pages/core/formats/json/restore.md, wiki/pages/core/formats/merge-types.md (no array or update text there, so unchanged), wiki/pages/core/formats/json/README.md, tests/vectors/README.md, wiki/pages/development/working-in-worktrees.md (no python, probe crate recipe)
  Wiki: updated wiki/pages/core/formats/json/update/README.md, wiki/pages/core/formats/json/update/conflicts.md, wiki/pages/core/formats/json/restore.md
  Wiki: missing — the probe page cannot take the amendment-1 probe finding within the word and folder limits (see Proposed)
  Wiki: saved ~15 min (json-triple-probes.md: ready probe and how to run it) | cost ~5 min (looking for how the e2e sandbox drives the CLI, for the manual reproduction)
  Proposed: records/build/software-development-and-management/proposed/json-triple-probe-entry-replacement.md
- 2026-11-10: review round 1/3 PASS (non-blocking: 1 suggestion — a replacement the same way plus an extra new entry in the same hunk is a needless conflict, e.g. base ["a","b"], ours ["a","X"], theirs ["a","X","Y"]; 2 nitpicks — `Middle::hunks` ~23 lines, `decide()` runs twice; 1 note — no e2e test, file near the limit). Merged into main.
  Wiki: must-read wiki/pages/core/formats/json/update/README.md — the old "arrays never conflict" bullet; I checked that the new bullet describes `entries.rs` as built (LCS by place; removal, move, and removal with an addition elsewhere are no replacement).
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a conflict is marked at the member that holds it, or the whole file merges by lines and stays a conflict; the Stop vector's expected-conflict and the root-array unit test follow that.
  Wiki: must-read wiki/pages/testing/probes/json-triple-probes.md — the reference unions arrays ("drop what only the base had and append what only theirs has"), so the unamended probe cannot see amendment 1; this confirms the worker's proposal is needed.
  Wiki: read records/design/architecture-management/ADR-020-json-merge.md (Amendment 1), .claude/rules/clean-code.md, wiki/pages/core/formats/json/restore.md
  Wiki: saved ~5 min (json-triple-probes.md: why the stock probe stays blind to this rule)
  Proposed: records/build/software-development-and-management/proposed/json-triple-probe-entry-replacement.md (worker's; I agree with it, joined as reviewer only in support, file unchanged)
- 2026-11-10: final testing (main 28db50e, tests on test/0.5.1 3d0d281): all scenarios pass; new e2e tests/e2e/tests/cli_json_array_replace.rs. One reported defect (minor): a project that already had the template's exact hook before the first apply keeps "echo finished" next to the template's new "echo theirs" after update. Leader: not a defect. The new render is combined onto the stored original (update-plan.md "Theirs: the new render"), which holds that hook as the project's own entry, and ADR-020 §2 never removes the project's entries. Same as 0.5.0's design; noted for the RC record.
  Wiki: must-read wiki/pages/core/formats/json/update/README.md — an entry the base had and the new render dropped leaves the file; replaced differently on both sides is a conflict
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a replaced entry is marked as a conflict that `ctxm resolve` ends
  Wiki: must-read wiki/pages/core/formats/json/restore.md — unapply as built, from the TSK-124 journey tests
  Wiki: must-read wiki/pages/core/history/resolve.md — resolve leaves the lock and stored copies in the resolved state
  Wiki: must-read wiki/pages/cli/README.md and wiki/pages/cli/output-and-exit-codes.md — exit codes, and `--version` exits 0
  Wiki: must-read wiki/pages/testing/e2e.md and wiki/pages/development/rust-workspace.md — e2e files share support through the library, 200-line file limit
  Wiki: also used wiki/pages/testing/probes/json-triple-probes/ (README, probe.md, variants.md) — the page is now a folder, so the paths in the task item are stale
  Proposed: none
