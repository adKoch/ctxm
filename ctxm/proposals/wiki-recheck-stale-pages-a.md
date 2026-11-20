---
id:
title: "Wiki: re-check pages not reviewed since 2026-10-13 (architecture, security, cli, core/history)"
status: proposed
requirement: REQ-004
release: 0.6
milestone: 1
branch:
depends_on: []
scope: [wiki/pages/architecture/**, wiki/pages/security/**, wiki/pages/cli/**, wiki/pages/core/history/**, wiki/pages/core/library/**, wiki/archive.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - 0.5 librarian release review
approved_by:
---
## Must read
- wiki/guidelines.md   # page form, rules need owner approval
## Goal
Pages last reviewed 2026-10-11..13 whose covered code has changed since are re-read against the code and corrected or archived, then given a new `reviewed:` date. Pages: security/README, architecture/{README,workspace,ports-and-adapters,modes}, cli/{output-and-exit-codes,library-and-config,update-command}, core/history/{README,update-and-unapply,status-and-diff}, core/history/plans/{apply-plan,apply-identifier,update-plan,original-flag}, core/library/{storage-and-pins,git-dependencies}.
## Acceptance criteria
```gherkin
Scenario: pages match the code
  Given each listed page
  When its statements are compared with the covered code and docs
  Then wrong statements are fixed and `reviewed:` is today's date
Scenario: rules are not changed
  Given a statement is a rule line that the code no longer follows
  When the page is checked
  Then it is reported as a rule proposal, not edited
```
## Constraints
Rule changes are proposals only; the glossary stays true.
## Out of scope
Code changes; pages outside the list.
## Testing notes
`scripts/check-wiki.sh`; `git diff` shows no rule line changed. The stale list comes from comparing `reviewed:` with the git history of `covers:` globs; wide globs inflate it, so read, don't trust it.
## Release notes
Wiki accuracy pass (no product change).
