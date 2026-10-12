---
id:
title: "`crates/cli/src/porcelain.rs` is over the 200-line file limit"
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: []
scope: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-035 worker]
approved_by:
---
## Goal
`crates/cli/src/porcelain.rs` holds every command's records (show, status, apply, and since TSK-035 update) and is
about 250 lines, over the 200-line limit of `.claude/rules/clean-code.md` (rule 11); TSK-039 adds more records to it.
TSK-035's scope allowed only new records in that file, not a split. The file should again be within the limit, with
the record format and every record unchanged.

## Acceptance criteria
```gherkin
Scenario: the porcelain records are unchanged
  Given the porcelain unit tests and the CLI end-to-end tests
  When they run after the change
  Then they pass unchanged, and no file of the porcelain code is over 200 lines
```

## Constraints
- Behaviour unchanged: every record kind, field and word stays as `docs/cli.md` describes.

## Out of scope
- New record kinds.

## Testing notes
`scripts/check.sh`; `wc -l` on the porcelain files.

## Release notes
none (internal).
