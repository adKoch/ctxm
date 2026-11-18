---
id:
title: "Taking a template out conflicts with the owner's edit on the line before its section"
status: proposed
requirement: REQ-009
release:
milestone:
branch:
depends_on: []
scope: []
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-155 worker
approved_by:
---
## Goal
Seen while writing TSK-155's core tests: the project has templates [a, b], so CLAUDE.md is
`# Mine\n\nMy notes.\n\n# A\n\nFrom a.\n\n# B\n\nFrom b.\n`. The owner edits `From a.` (the last line of a's section,
right before b's), then takes b out (`plan_unapplying`). CLAUDE.md is planned conflicted: the update's Markdown merge
falls back to lines once b's heading is gone, and diff3 treats the owner's edit and the removal of b's section as
one hunk because they touch. An edit one line further up merges cleanly (TSK-155's test edits that one).

Unapplying a project's last template does not have this: its Markdown restore (ADR-016 decision 1) keeps an edit
next to the template's part. REQ-009 §2.2 asks for local edits to be kept "where they merge cleanly", so the current
result meets it, but the owner sees a conflict that the 0.6 unapply would not show. Whether taking one template out
should keep such an edit too is a behaviour change, so the owner should decide.

## Acceptance criteria
```gherkin
Scenario: an edit on the line before the section taken out
  Given a project with templates [A, B] that both add a section to CLAUDE.md, and the owner edited the last line of
    A's section, right before B's
  When B is unapplied
  Then (owner to decide) CLAUDE.md keeps the owner's edit and loses B's section without a conflict, or the conflict
    stays as now
```

## Testing notes
- Reproduce in `crates/core/src/unapply/tests/taking_out.rs`: give `a.md` one paragraph only and edit it.
