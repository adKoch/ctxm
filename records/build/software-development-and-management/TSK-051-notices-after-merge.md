---
id: TSK-051
title: THIRD-PARTY-NOTICES lists every package of the merged main
status: completed
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-051-notices-after-merge
depends_on: [TSK-021]
scope: [THIRD-PARTY-NOTICES]
wiki:
  - wiki/pages/development/scripts.md   # when scripts/notices.sh runs and what check-notices compares
  - wiki/pages/development/working-in-worktrees.md   # branch and worktree handling
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-021 Leader (scripts/check.sh after the merge)]
approved_by: standing approval (correction)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/development/packaging.md   # how THIRD-PARTY-NOTICES is generated and checked (TSK-021 built it)

## Goal
`scripts/check.sh` passes on `main` again: THIRD-PARTY-NOTICES covers every package the release bundles,
including the ones merged after TSK-021 branched.

## Acceptance criteria
```gherkin
Scenario: the notices match the merged dependencies
  Given main with TSK-021 and TSK-049 merged
  When scripts/check.sh runs
  Then check-notices passes and every step is ok

Scenario: the CodeMirror commands package is credited
  Given the web UI bundles @codemirror/commands since TSK-049
  When THIRD-PARTY-NOTICES is read
  Then it holds a section for @codemirror/commands with its MIT license text
```

## Constraints
- THIRD-PARTY-NOTICES is a generated file: its content comes from the project's own generator, not hand edits.
- No change to dependencies, lockfiles or the generator.

## Out of scope
- Changing how the notices are produced or checked.

## Testing notes
- `scripts/check.sh` on the branch; the check-notices step shows no diff.

## Release notes
- Third-party notices credit the CodeMirror commands package used for undo in the merge view.

## Log
- 2026-10-13: written by the Leader. After merging TSK-021 (2e77a7a), check-notices failed on main: the
  generated notices lacked @codemirror/commands 6.11.1, added by TSK-049 after TSK-021 branched. Correction with
  standing approval; main is held locally (not pushed) until this merges.
- 2026-10-13: librarian batch 4a3dba8 set `wiki:` and Must read (no flags). Dispatched to worker (worktree), milestone 5 wave 2.
- 2026-10-13: submission d2bb978 (THIRD-PARTY-NOTICES regenerated: 31 → 32 npm packages, @codemirror/commands
  added; one descriptive bullet in wiki/pages/development/packaging.md outside `scope`, accepted by the Leader as a
  description, not a rule). Worker's lines:
  Wiki: must-read wiki/pages/development/packaging.md — the check regenerates into .cache/notices/ and any differing byte fails, so the fix was to rerun scripts/notices.sh and commit its output.
  Wiki: read wiki/pages/development/scripts.md (a dependency change means running scripts/notices.sh and then committing THIRD-PARTY-NOTICES)
  Wiki: updated wiki/pages/development/packaging.md — notices go stale through a merge alone (two branches each pass check-notices, their merge does not); regenerate after merging a dependency change
  Wiki: saved ~5 min (wiki/pages/development/packaging.md)
- 2026-10-13: dispatched to reviewer, review round 1.
- 2026-10-13: review round 1 PASS on d2bb978. Non-blocking issue: the new packaging.md bullet gives a wrong cause
  (TSK-049's branch had no check-notices); fix folded into TSK-053, which has the page in scope. Reviewer's lines:
  Wiki: must-read wiki/pages/development/packaging.md — the check regenerates into `.cache/notices/` and fails on any differing byte, so a passing check-notices on the branch shows the file is exactly what the generator writes, with no hand edits.
  Wiki: read wiki/pages/development/scripts.md (via the task's wiki:), records/build/software-development-and-management/TSK-053-packaging-wording.md (it has the same page in scope)
  Wiki: saved ~3 min (wiki/pages/development/packaging.md)
- 2026-10-13: merged into main.
