---
id: TSK-094
title: "Wiki check: warn when a page does not open with a one-sentence summary"
status: submitted
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-094-check-wiki-summary-warning
depends_on: []
scope: [scripts/check-wiki.sh, docs/scripts.md, wiki/pages/development/wiki-pages.md, wiki/pages/development/scripts.md]
wiki:
  - wiki/pages/development/scripts.md   # when each script runs; what the wiki check is for
  - wiki/guidelines.md   # the summary rule and the other limits the check mirrors
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-02 — "Warn for 0.4 (Recommended)")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/wiki-pages.md   # form rules the warning checks, and the check script's scope
- wiki/guidelines.md   # the summary rule the check enforces

## Goal
`scripts/check-wiki.sh` warns about each wiki page that does not open with a one-sentence summary (REQ-004 §2.4,
wiki/guidelines.md). In 0.4 it is a warning that does not fail the check.

## Acceptance criteria
```gherkin
Scenario: a page without a summary is named
  Given a wiki page whose text does not open with a one-sentence summary
  When scripts/check-wiki.sh runs
  Then it names the page as a warning and still exits 0

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- Under 5 s added to the check.

## Out of scope
- Fixing the pages (the librarian's maintenance batch). Making it an error (0.5).

## Testing notes
- Run the check on a temporary copy with a page lacking a summary.

## Release notes
- The wiki check warns about pages without a one-sentence summary.

## Log
- 2026-11-02: written by the Leader from the owner's answer ("Warn for 0.4 (Recommended)"). Librarian references before dispatch.
- 2026-11-02: librarian batch 7342b7d set wiki: and Must read. Scope extended by the Leader with wiki/pages/development/scripts.md. Dispatched to worker (worktree), milestone 2 wave 4.
