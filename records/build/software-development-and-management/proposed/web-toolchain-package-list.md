---
id: TSK-nnn
title: The web toolchain page's npm package list lacks the merge view
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-020]
scope: [wiki/pages/development/web-toolchain.md]
wiki: [wiki/pages/development/web-toolchain.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-020 worker]
approved_by:
---
## Must read

## Goal
`wiki/pages/development/web-toolchain.md`, "Where the tools come from", lists the npm packages pinned by
`web/package-lock.json` and says the owner accepted "this set" (ADR-012 decision 3, TSK-019 Log). TSK-020 adds
`@codemirror/merge` (runtime) with `@codemirror/language`, `@codemirror/streamparser`, `@lezer/common`,
`@lezer/highlight` and `@lezer/lr` (all MIT, no install scripts, from registry.npmjs.org). Once TSK-020 merges, the
page names a set that is no longer the lock's, and a reader cannot tell which packages were accepted when. The page
was outside TSK-020's scope.

## Acceptance criteria
```gherkin
Scenario: the page names what the lock pins
  Given TSK-020 merged with its reviewer's decision on the dependency
  When a reader opens the toolchain page
  Then it lists the merge view's packages beside the others, with the task and decision that accepted them
```

## Constraints
- Description only; no rule line changes.

## Out of scope
- Changing the lock or any package.

## Testing notes
`scripts/check-wiki.sh` passes; the list matches the `packages` of `web/package-lock.json` (non-dev entries).

## Release notes
None (documentation).
