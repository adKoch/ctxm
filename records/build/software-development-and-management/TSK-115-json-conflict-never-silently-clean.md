---
id: TSK-115
title: "Fix: a JSON conflict found per key is never turned into a clean line merge"
status: submitted
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-115-json-conflict-never-silently-clean
depends_on: [TSK-113]
scope: [crates/core/src/json/mod.rs, crates/core/src/json/update/**, crates/core/src/json/tests/**, crates/core/src/unapply/tests/**, crates/core/tests/vectors/operations.rs, tests/vectors/json/**, tests/vectors/README.md, wiki/pages/core/formats/json/**, wiki/pages/core/formats/handler-pitfalls.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-107 reviewer
approved_by: standing approval (fix within ADR-004 and REQ-005 §3, Leader triage 2026-11-09)
---
## Must read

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
  When I read json/restore.md and json/update.md
  Then they say that a conflict the per-key merge cannot mark makes the whole file a conflict
```

## Constraints
- ADR-004 and ADR-020 §5–6. Data is never lost: the ours side stays byte for byte.
- json/update.md is at 599 of 600 words: if TSK-113 has not split it, split it first.

## Out of scope
- The line merge for other formats (no change to `merge_lines` itself).

## Testing notes
- A golden vector from the reproduction; core unit tests; `scripts/check.sh`.

## Release notes
- A JSON update or unapply never reports a clean result where it found a conflict it could not mark.

## Log
- 2026-11-09: written by the Leader from the TSK-107 review (finding 1 and suggestion 2): a fix within ADR-004, standing approval. After TSK-113 (shared json/ files). Librarian references before dispatch.
