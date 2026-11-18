---
id:
title: "Core: a template a draft leaves out still holds files, unlike unapply --template"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-169]
scope: [crates/core/src/draft/apply.rs, crates/core/src/draft/tests/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-169 worker]
approved_by:
---
## Goal
Since TSK-169 a template taken out with `ctxm unapply --template` always leaves (REQ-009 §6.2): a file only it wrote
that the owner edited or deleted stays as the owner left it and is no longer managed. Applying a draft that leaves a
template out still gives such a file back with `unapply::give_back`, which holds it: the file stays managed and the
template stays listed in the lock after the draft's templates (`Recording::finish`), so a later update keeps
planning it. Two ways of taking the same template out now end differently. §6.2 names "taking one template out of
several"; whether a draft leaving a template out counts is for the owner (the core switch is one line in
`draft/apply.rs`: `unapply::release` is ready, today `pub(super)`).

## Acceptance criteria
```gherkin
Scenario: a draft that leaves a template out takes it out as unapply --template does
  Given a project with [A, B], where the owner edited a file only B wrote
  When a draft with [A] is applied
  Then the file stays as the owner edited it, is no longer managed, and the lock lists only A
```

## Out of scope
- The CLI's `ctxm apply` of a draft (TSK-161).

## Testing notes
- Core tests in `draft/tests/applying_kept.rs`.
