---
id:
title: "JSON array entry changed on both sides: both versions kept, no conflict"
status: became TSK-125
requirement: REQ-005
release:
milestone:
branch:
depends_on: []
scope: []
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - Leader (2026-11-10, owner's install smoke test of v0.5.0 in a scratch home)
approved_by:
---
## Goal
A question for the owner, not a defect against ADR-020: array entries have no identity, so an entry changed on
both sides is "old removed, new added" on each side, and union keeps both new entries. For `.claude/settings.json`
hooks this means a hook the project edited (`echo mine`) and the template's edit of the same hook (`echo theirs`)
both end up in the file, both run, and no conflict is reported. Possible outcome: an entry removed on both sides
and replaced differently on each is a conflict, as an object key changed on both sides is (ADR-020 §5).

## Observed (v0.5.0)
Stop hook `[{"hooks":[{"type":"command","command":"echo finished"}]}]` in both; project changed it to `echo mine`,
the template to `echo theirs`; `ctxm update` → clean, `Stop` holds both entries.

## Release notes
- (if taken) An array entry replaced differently by the project and the template is shown as a conflict.
