---
id: TSK-111
title: "Wiki check: a page with no one-sentence summary is an error"
status: completed
requirement: REQ-004
release: 0.5
milestone: 2
branch: task/TSK-111-wiki-summary-error
depends_on: []
scope: [scripts/check-wiki.sh, docs/scripts.md, wiki/pages/development/wiki-pages.md]
wiki:
  - wiki/pages/development/scripts.md   # which script runs when; docs/scripts.md sits beside it
  - wiki/pages/testing/tiers.md   # the minimal tier runs the wiki check
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (owner-approved for 0.5, REL-v0.4.0-rc.1 "For 0.5")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/wiki-pages.md   # how the summary check reads a page; its text says "warns" and must change with the script
- wiki/guidelines.md   # the rule (summary first sentence) and the Checks section

## Goal
`scripts/check-wiki.sh` fails when a wiki page does not open with a one-sentence summary, instead of warning (the
owner's decision for 0.5, REL-v0.4.0-rc.1; the rule is in `wiki/guidelines.md`).

## Acceptance criteria
```gherkin
Scenario: a missing summary fails the check
  Given a wiki page that opens without a one-sentence summary
  When scripts/check-wiki.sh runs
  Then it exits non-zero and names the page

Scenario: a page opening with bold text
  Given a page whose summary sentence starts with bold text
  When the check runs
  Then it is taken as a summary, not as a list (seen in 0.4, TSK-094 log)

Scenario: today's wiki passes
  When scripts/check.sh runs on main
  Then it passes
```

## Constraints
- The librarian's release-start batch runs first, so today's pages already have summaries.

## Out of scope
- Writing or changing wiki pages (the librarian's), except `wiki/pages/development/wiki-pages.md`, which describes the check.
- `wiki/guidelines.md` (a rule file: the owner decides its change).

## Testing notes
- Run the check on a temporary copy of the wiki with one page changed.

## Release notes
- The wiki check now fails on a page with no summary.

## Log
- 2026-11-09: written by the Leader from REL-v0.4.0-rc.1 "For 0.5". Wave 1, after the librarian's release-start batch.
- 2026-11-09: scope adds wiki/pages/development/wiki-pages.md (librarian flag: it says the check warns without failing). The wiki/guidelines.md "Checks" line is a rule change: to the owner.
- 2026-11-09: librarian release-start batch 3e23980 set wiki: and Must read. Dispatched to worker (worktree), wave 1.
- 2026-11-09: worker submission 273adfc; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/development/wiki-pages.md — the check treated a paragraph opening with bold text as a list item, and its text said the check "warns, without failing (0.4)"; both changed with the script
  Wiki: must-read wiki/guidelines.md — the summary rule is REQ-004 §2.4 under Limits, and the Checks section describes the script (out of scope, so filed as a proposal)
  Wiki: read wiki/pages/development/scripts.md
  Wiki: updated wiki/pages/development/wiki-pages.md
  Wiki: saved ~5 min (wiki/pages/development/wiki-pages.md)
  Proposed: records/build/software-development-and-management/proposed/wiki-summary-check-now-fails.md
- 2026-11-09: owner approved the rule change ("Yes, change it"): after this task merges, wiki/guidelines.md § Checks and wiki/pages/development/scripts.md say a page without a one-sentence summary fails the check. Done by the librarian with proposed/wiki-summary-check-now-fails.md (standing approval).
- 2026-11-09: review round 1/3 PASS (a nitpick and a note, non-blocking). Merged into main.
  Wiki: must-read wiki/pages/development/wiki-pages.md — the check took a paragraph opening with bold text for a list item and only warned (0.4); I checked that both the text and the regex changed
  Wiki: must-read wiki/guidelines.md — § Checks still says "in 0.4 the warning does not fail the check" (line 47); the guidelines are out of this task's scope and the worker's proposal covers them
  Wiki: read wiki/pages/development/scripts.md, wiki/pages/testing/tiers.md (via .claude/rules/verification.md)
  Wiki: missing how to run scripts/check-wiki.sh on a temporary copy of the wiki (ensure_devshell fails on the copy; it has to run through `nix develop -c`). Saved in /home/adam/projects/context-manager/.claude/worktrees/agent-ae146628be1b62140/agents/reviewer/wiki-check-on-a-copy.md
  Wiki: saved ~5 min (wiki/pages/development/wiki-pages.md) | cost ~3 min (running the check on a copy of the wiki)
