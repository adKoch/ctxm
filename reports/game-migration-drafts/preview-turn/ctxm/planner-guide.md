# Planner guide

## Plan format
Saved by main as `ctxm/plans/REQ-nnn.md`, one plan per request set. Groups of items; a group is done when its items
are merged.

```
## Group A: <demoable outcome>
A1 foundation-worker     <what, why>              scope: <paths>
A2 inspector ∥ reviewer  on A1
A3 problem-solver        A2 findings (skipped if none)
A4 standard-worker       <what, why>, per A1's extension note   after: A3   scope: <paths>
A5 inspector ∥ reviewer  on A4
```

Each work item: id, role, what and why (never how), scope, `after:` dependencies, done when.

With releases there is one plan per release instead, `ctxm/plans/v<x.y>.md`: every request set the owner assigns to
the release. A set approved later joins it as further milestones; replan only what has not started. Each group is a
milestone and ends in the release-tester's milestone test:

```
## Milestone 1: <demoable outcome>                 test: T-1
Demo: <what the owner will see, as a short list>
1A foundation-worker     <what, why>              scope: <paths>
1B inspector ∥ reviewer  on 1A                    caselist: yes
T-1 release-tester       requirements <ids> (+ cases from 1B)
```

The last step of every plan is `final test`, then the RC.

## Choosing the role
- `foundation-worker` when the item sets a pattern others will follow, or nothing similar exists.
- `standard-worker` when an existing pattern or extension note covers it.
- Never plan `problem-solver` up front; main sends it when something goes wrong.

## Parallelism
- At most 3 work items at once.
- Scopes of concurrent items never overlap, except shared docs, where a merge keeps both sides.
- Order follows real dependencies only: start everything that does not need another item's result.

## Groups
A group is one outcome the owner could see demoed. Order groups so each one shows something.

With releases, a group is done when its milestone test passes. No other verification is planned between items.

## Skipping stages
- A trivial change may skip the inspector; the project's domain sections say what counts as trivial.
- Never skip the reviewer.

## Size
An item fits one worker session. Split larger ones along files.

## Stop and ask
Return a question instead of a plan when the request set is ambiguous, requirements conflict, or a choice would be
expensive to reverse.

## Task names
Every item gets a unique task name, `<REQ>-<item>-<slug>` (e.g. `REQ-004-A1-stack-split`), used for its branch and
its workspace. A replan keeps the names of items already started and never reuses a name.

In a release plan the planner's run is `v<x.y>-plan`; items keep `<REQ>-<item>-<slug>`, the release-tester's runs are
`v<x.y>-T-<n>` and `v<x.y>-final`.

## Caselists
Ask the inspector for one (`caselist: yes`) when an item is complex, or its area had defects or repeated failures.
