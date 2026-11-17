---
id: TSK-150
title: "User guide: an outline loop shows once per place"
status: completed
requirement: REQ-008
release: 0.6
milestone: 9
branch: task/TSK-150-outline-loop-doc-line
depends_on: [TSK-149]
scope: [docs/web-ui.md, wiki/pages/web-ui/lineage/outline/README.md]
wiki:
  - wiki/pages/web-ui/lineage/outline/shape.md   # how loops and repeated branches are shown now
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-149 reviewer
approved_by: standing approval for corrections (Leader triage 2026-11-17; behaviour unchanged)
---
## Must read
[worker, reviewer]
- wiki/pages/web-ui/lineage/outline/shape.md   # loops show once per place they are reached from

## Goal
Since TSK-149 the outline shows a link loop once per place it is reached from, but `docs/web-ui.md` (around line 76)
still says a loop is "shown once", so the user guide no longer matches what the owner sees. Also,
`wiki/pages/web-ui/lineage/outline/README.md` line 26 is a 181-character prose line where the page wraps at about 120.
Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: the guide matches the outline
  Given a link loop reached from two places in the outline
  When the owner reads the outline part of docs/web-ui.md
  Then it says the loop is shown once at each place it is reached from, never repeated without end,
    and outline/README.md's prose wraps like the rest of the page
```

## Constraints
- Text only; no code change.

## Out of scope
- Any other wording in the guide.

## Testing notes
- Read the outline paragraph of docs/web-ui.md against the outline with a loop.

## Release notes
- (internal) The user guide describes outline loops as they are shown.

## Log
- 2026-11-17: from the TSK-149 review suggestion and nitpick; triaged as a correction. References set by the Leader. Dispatched to worker.
- 2026-11-17: submission 6f9eb2b. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/outline/shape.md — "a loop shows once per place it is reached from"; a link back to a template on the way down is never followed, so every walk ends
  Wiki: read wiki/pages/web-ui/lineage/outline/README.md
  Wiki: saved ~5 min (shape.md)
- 2026-11-17: review round 1: PASS, no findings. Merged into main (6d2fc8d); scripts/check.sh ok.
  Wiki: must-read wiki/pages/web-ui/lineage/outline/shape.md — a link back to a template on the way down is never followed, so every walk ends; a loop shows once per place it is reached from, and each loop template has the problem
  Wiki: read wiki/pages/web-ui/lineage/outline/README.md
  Wiki: saved ~3 min (shape.md)
