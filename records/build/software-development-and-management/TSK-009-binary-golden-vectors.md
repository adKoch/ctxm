---
id: TSK-009
title: Golden vectors hold binary and CRLF cases byte for byte
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-009-binary-golden-vectors
depends_on: [TSK-005]
scope: [crates/core/tests/vectors/**, tests/vectors/whole-file/**, tests/vectors/text/**, tests/vectors/README.md, .gitattributes, wiki/pages/development/golden-vectors.md, wiki/pages/testing/golden-vectors.md]
wiki:
  - wiki/pages/core/formats/handler-pitfalls.md   # CRLF and BOM shapes the CRLF case must keep byte for byte
  - wiki/pages/core/library/templates.md   # merge types and defaults: with none set, an existing binary file is skipped
  - wiki/pages/development/rust-workspace.md   # clean-code rules apply to the harness code
  - wiki/pages/development/working-in-worktrees.md   # shell limits, temporary files
rounds: { review: 2/3, defect: 0/3 }
found_by: [TSK-002 reviewer, TSK-002 worker]
approved_by: adam koc (standing approval for corrections, CLAUDE.md; proposed vector-harness-binary-cases)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/golden-vectors.md   # the layout and runner this task extends (UTF-8 reading today)
- wiki/pages/core/formats/text-and-whole-file.md   # whole-file and text behaviour the binary and CRLF cases prove

## Goal
Golden vectors can prove "never overwritten silently" and "byte-exact" for binary files and CRLF files too, so these
promises are checked by data, not only by unit tests. Behaviour of the product does not change.

## Acceptance criteria
```gherkin
Scenario: a binary vector case is compared byte for byte
  Given a whole-file case whose existing file, fragment and expected output are non-UTF-8 bytes
  When scripts/test.sh runs
  Then the case passes only when the output is byte-identical to the expected file

Scenario: a binary file is never overwritten without a merge type
  Given a binary existing file and a binary fragment with no merge type
  When the case runs
  Then the expected output is the existing file's bytes, unchanged

Scenario: CRLF case files keep their line endings
  Given a text case whose files use CRLF line endings
  When the repository is cloned on any platform and the case runs
  Then git has not normalised the case files and the case compares the CRLF bytes

Scenario: a failing binary case is reported readably
  Given a binary case whose expected output differs from the actual output
  When scripts/test.sh runs
  Then the failure names the case folder and shows where the bytes first differ, without dumping raw binary
```

## Constraints
- Correction under the standing approval: product code (`crates/core/src/**`) does not change.
- Text cases keep comparing as they do now; the case-file format stays readable for text.
- `.gitattributes` marks vector case files so git never normalises or diffs them as text where that would change bytes.

## Out of scope
- New merge types or handler behaviour; line-ending fixes in handlers (TSK-006).

## Testing notes
Add at least one real binary case (e.g. a small PNG) for `replace`, `skip-if-exists` and no merge type, and one CRLF
text case; break one expected file on purpose to see the failure report.

## Release notes
Golden vectors cover binary and CRLF files byte for byte.

## Log
- 2026-10-11: created by the Leader from proposed/vector-harness-binary-cases.md (correction, standing approval).
  Milestone 2, wave 2.
- 2026-10-11: librarian references batch 60d2848 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree), in parallel with the other wave-2 task (no shared files).
- 2026-10-11: submission b940d62 on task/TSK-009-binary-golden-vectors. Worker's lines:
  Wiki: must-read wiki/pages/development/golden-vectors.md — layout is one folder per case, `expected` or `expected-conflict`, and the runner is the single `vectors` test target.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole-file `skip-if-exists` and no merge type both return the existing bytes, and content is `&[u8]` so binary is never converted to text.
  Wiki: read wiki/pages/core/formats/handler-pitfalls.md, wiki/pages/core/library/templates.md (no merge type means an existing file is skipped), wiki/pages/development/rust-workspace.md, wiki/pages/development/working-in-worktrees.md (one command per call; `agents/worker/tmp-task/` has to be created first)
  Wiki: updated wiki/pages/development/golden-vectors.md, wiki/pages/testing/golden-vectors.md, tests/vectors/README.md
  Wiki: saved ~5 min (development/golden-vectors.md) | cost ~3 min (a shell refused a compound sed/heredoc command, so I used Edit and Write; `agents/worker/tmp-task/` did not exist in the fresh worktree)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (1 blocking: text-case failures now print decimal byte lists; docs claim otherwise. .gitattributes verified with a fresh autocrlf clone). Reviewer's lines:
  Wiki: must-read wiki/pages/development/golden-vectors.md — one folder per case with `expected` or `expected-conflict`, run by the single `vectors` test target. I used this to run only that target on a broken clone.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole-file `skip-if-exists` and no merge type return the existing content, and content is `&[u8]`. This confirms the expected files of the binary skip and no-merge-type cases.
  Wiki: read wiki/pages/development/working-in-worktrees.md, wiki/pages/core/formats/handler-pitfalls.md, .claude/rules/clean-code.md, .claude/rules/verification.md
  Wiki: missing — nothing warns that moving a test type from `String` to `Vec<u8>` changes its derived Debug output. Noted for the librarian in agents/reviewer/golden-vector-failure-wording.md.
  Wiki: saved ~3 min (development/golden-vectors.md, test target name) | cost ~2 min (how to run only the vectors target on a clone)
- 2026-10-11: findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission 75f35b0 (blocking fixed; suggestion done). Worker's lines:
  Wiki: must-read wiki/pages/development/golden-vectors.md — the runner is one `vectors` test target that lists each failing case by folder name, with the expected and actual output.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole-file with no merge type returns the existing bytes unchanged (`SkippedWithoutMergeType`).
  Wiki: read wiki/pages/core/formats/handler-pitfalls.md, wiki/pages/core/library/templates.md, wiki/pages/development/rust-workspace.md, wiki/pages/development/working-in-worktrees.md (one command per call; git commands cannot be chained)
  Wiki: also used wiki/pages/development/golden-vectors.md and tests/vectors/README.md (no change needed this round)
  Wiki: saved ~2 min (development/golden-vectors.md) | cost ~1 min (a chained `git add && git commit` call was refused by the shell, so I ran the commands separately)
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (1 nitpick, no change needed). Reviewer's lines:
  Wiki: must-read wiki/pages/development/golden-vectors.md — the single `vectors` test target lists each failing case by folder name; I ran only that target on the broken clone.
  Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole-file with no merge type or `skip-if-exists` returns the existing bytes, which is why the kind-only case reports identical bytes.
  Wiki: read wiki/pages/development/working-in-worktrees.md, .claude/rules/clean-code.md, .claude/rules/verification.md
  Wiki: missing — after cloning with `git -c core.autocrlf=true clone`, set `core.autocrlf true` in the clone too. Otherwise `git status` shows every non-vector file as modified. Noted in agents/reviewer/golden-vector-failure-wording.md (unchanged; the command there should get `git config core.autocrlf true` after the clone).
  Wiki: saved ~5 min (my own round 1 note, agents/reviewer/golden-vector-failure-wording.md) | cost ~1 min (the git status noise after the clone, explained above)
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
