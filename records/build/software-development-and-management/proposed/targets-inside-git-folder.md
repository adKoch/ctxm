---
id:
title: A template may target files inside `.git/`
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: []
scope: []
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-014 worker]
approved_by:
---
## Goal
`check_relative` and the history accept a target such as `.git/hooks/pre-commit` or `.git/config`, so a template
(and later a subscribed source) can install a git hook or change `core.hooksPath`, which runs code on the user's next
commit. The apply plan of TSK-014 marks such a change as able to run code (`CodeRisk::GitFolder`), so it is not
unreviewed, but nothing decides whether ctxm should write there at all. ADR-008 lists what a target may not do
(leave the project); `.git/` is inside the project. This needs an owner decision: refuse targets with a `.git`
segment, or keep them and rely on the mark.

## Acceptance criteria
```gherkin
Scenario: a template targets the git folder
  Given a template whose entry targets `.git/hooks/pre-commit`
  When it is flattened or applied
  Then the outcome is the one the owner decided (refused with a named error, or planned with the code-running mark)
```

## Constraints
- A decision for the owner (ADR-008 scope); no change before it.

## Out of scope
- Other folders of tools that run code (`.husky/`, `.vscode/tasks.json`).
