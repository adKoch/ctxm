---
id: TSK-009
title: Golden vectors hold binary and CRLF cases byte for byte
status: submitted
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-009-binary-golden-vectors
depends_on: [TSK-005]
scope: [crates/core/tests/vectors/**, tests/vectors/whole-file/**, tests/vectors/text/**, tests/vectors/README.md, .gitattributes, wiki/pages/development/golden-vectors.md, wiki/pages/testing/golden-vectors.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-002 reviewer, TSK-002 worker]
approved_by: adam koc (standing approval for corrections, CLAUDE.md; proposed vector-harness-binary-cases)
---
## Must read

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
