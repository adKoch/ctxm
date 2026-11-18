---
id:
title: "The lock keeps a project's templates in name order, not the order they were added"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: []
scope: [crates/core/src/history/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-153 worker
approved_by:
---
## Goal
ADR-022 §1 and REQ-009 §2.1 flatten a project's templates "in the order they were added". The history sorts
`templates` by name (`History::sorted`, `render_lock`, `parse_lock`), so the order added is never stored and cannot be
recovered: TSK-153's update flattens the whole in name order. With one template nothing differs; once TSK-154 adds a
second template, a project that added `b` before `a` would be planned as `a, b` (which template's entry wins, and the
order parts are combined into a shared file).

## Out of scope
Whether this is a correction or a requirement question (lock format, ADR-022) is the Leader's call.
