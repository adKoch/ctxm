---
id:
title: "Wiki: re-check pages not reviewed since 2026-10-13 (formats, testing, web-ui, development)"
status: proposed
requirement: REQ-004
release: 0.6
milestone: 1
branch:
depends_on: []
scope: [wiki/pages/core/formats/**, wiki/pages/core/rendering/**, wiki/pages/testing/**, wiki/pages/web-ui/**, wiki/pages/development/**, wiki/archive.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - 0.5 librarian release review
approved_by:
---
## Must read
- wiki/guidelines.md   # page form, rules need owner approval
## Goal
Same as wiki-recheck-stale-pages-a.md for the other areas. Pages: core/formats/{markdown/README,markdown/merge-and-replace,markdown/update,markdown/restore,text-and-whole-file,toml/README,line-merge/README,pitfalls/edge-shapes}, core/rendering/{README,j2-suffix}, testing/{e2e,tiers,golden-vectors,probe-matrices,probing-refusals}, testing/probes/{server-probes,bom-probes,section-merge-probes,history/*}, testing/library-probes/library-path-probes, web-ui/{contract,checks/README,editor/README,editor/merge-view,screens/operations,screens/screens-0-2/projects}, development/{rust-workspace,web-toolchain}.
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
Rule changes are proposals only. Run after wiki-free-full-folders-0.6.md if both are approved (moves change paths).
## Out of scope
Code changes; pages outside the list.
## Testing notes
`scripts/check-wiki.sh`; `git diff` shows no rule line changed.
## Release notes
Wiki accuracy pass (no product change).
