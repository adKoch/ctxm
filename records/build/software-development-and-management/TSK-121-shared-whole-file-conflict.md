---
id: TSK-121
title: "The whole-file conflict of the JSON and TOML updates is written once"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-121-shared-whole-file-conflict
depends_on: []
scope: [crates/core/src/merge/**, crates/core/src/json/update/fallback.rs, crates/core/src/toml/conflict.rs, wiki/pages/core/formats/line-merge/conflict-markers.md, wiki/pages/core/formats/json/update/conflicts.md, wiki/pages/core/formats/toml/update.md]
wiki:
  - wiki/pages/core/formats/line-merge/marker-line-endings.md   # how conflict blocks take the file's line ending
  - wiki/pages/core/formats/pitfalls/handler-pitfalls.md   # why a clean line merge must not hide a conflict (`diffy`)
  - wiki/pages/core/formats/line-merge/README.md   # the line-based merge the shared step wraps
  - wiki/pages/development/golden-vectors.md   # the two vectors that must keep their result
  - wiki/pages/development/merge-and-check-recipes.md   # running the checks for a shared-module change
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-119 worker
approved_by: standing approval (correction, behaviour unchanged; Leader triage 2026-11-10)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/json/update/conflicts.md   # closest model (TSK-115): the whole-file conflict's shape, one of the two copies
- wiki/pages/core/formats/toml/update.md   # the other copy (TSK-119) and its unit tests
- wiki/pages/core/formats/line-merge/conflict-markers.md   # the marker shape both copies write

## Goal
The JSON update (`crates/core/src/json/update/fallback.rs`, TSK-115) and the TOML update
(`crates/core/src/toml/conflict.rs`, TSK-119) each hold the same function that writes a whole-file conflict (the
three whole texts between the markers, in the file's line ending, a side without a final break given one) and the
same "a clean line merge becomes that conflict" step. TSK-119's scope did not reach the JSON file or the shared merge
module, so the TOML copy repeats the JSON one, against the clean-code rule "don't repeat logic"
(`.claude/rules/clean-code.md` §17). One copy keeps the two updates from drifting apart. Behaviour unchanged.

## Acceptance criteria
```gherkin
Scenario: the JSON and TOML updates keep their whole-file conflicts
  Given the vectors update-unmarkable-conflict-is-a-whole-file-conflict in tests/vectors/json and tests/vectors/toml
  When the vectors run
  Then both keep their expected results

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- No change in behaviour; every vector keeps its result.
- Runs alongside TSK-120: do not change `crates/core/src/toml/items.rs`, `three_way.rs` or the TOML tests and vectors.

## Out of scope
- Any change to when the whole-file conflict is used.

## Testing notes
- Golden vectors and core unit tests; `scripts/check.sh`.

## Release notes
- None (internal clean-up).

## Log
- 2026-11-10: triaged by the Leader from proposed/shared-whole-file-conflict.md: correction (behaviour unchanged, one worker session, serves the release) → standing approval, same wave as TSK-120 (code scopes apart). Scope adds the JSON and TOML wiki pages that describe the conflict. Librarian references before dispatch.
- 2026-11-10: librarian batch 1a6733c set wiki: and Must read. Dispatched to worker (worktree).
- 2026-11-10: worker submission 2883598; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — the whole-file conflict is the three whole texts, ours byte for byte, and a side without a final break gets the file's line ending before the next marker. A conflicted line merge is kept.
  Wiki: must-read wiki/pages/core/formats/toml/update.md — the TOML copy is `conflict::conflicted_by_lines`, covered by `a_conflict_found_per_key_never_ends_clean_by_lines` and `a_whole_file_conflict_of_a_crlf_file_has_crlf_markers`.
  Wiki: must-read wiki/pages/core/formats/line-merge/conflict-markers.md — every marker is a whole line ending in the file's line ending (the first break of ours, `\n` without one).
  Wiki: updated wiki/pages/core/formats/line-merge/conflict-markers.md (new section "Whole-file conflict": where the one shared copy lives and its unit test)
  Wiki: updated wiki/pages/core/formats/json/update/conflicts.md, wiki/pages/core/formats/toml/update.md (both now point to `merge::conflicted_by_lines`)
  Wiki: saved ~5 min (json/update/conflicts.md, toml/update.md: both pages named the two copies and their tests directly)
- 2026-11-10: review round 1/3 PASS (scripts/check.sh ok; behaviour unchanged; scope kept). Non-blocking, for the librarian: (1) json/update/conflicts.md:38 and toml/update.md:19–20 are over 120 columns after the rewrap; (2) conflict-markers.md "Whole-file conflict" names one of the two new unit tests (missing `a_conflicted_line_merge_of_a_conflict_found_per_key_is_kept`); json/update/conflicts.md `covers:` lacks crates/core/src/merge/whole_file_conflict.rs. Merged into main.
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — the whole-file conflict is the three whole texts, ours byte for byte, and a side without a final break gets the file's line ending before the next marker; a conflicted line merge is kept. I used this to check that the moved body is unchanged.
  Wiki: must-read wiki/pages/core/formats/toml/update.md — the TOML copy was `conflict::conflicted_by_lines`, covered by `a_conflict_found_per_key_never_ends_clean_by_lines` and `a_whole_file_conflict_of_a_crlf_file_has_crlf_markers`. Both still pass through the re-export.
  Wiki: must-read wiki/pages/core/formats/line-merge/conflict-markers.md — every marker is a whole line in the file's line ending (the first break of ours, `\n` without one), and a vector change must only add files (`git diff --name-status main...<ref> -- tests/vectors | grep -v ^A` empty). I checked both.
  Wiki: read wiki/pages/core/formats/line-merge/conflict-markers.md, json/update/conflicts.md, toml/update.md
  Wiki: saved ~5 min (json/update/conflicts.md and toml/update.md named both copies and their tests)
