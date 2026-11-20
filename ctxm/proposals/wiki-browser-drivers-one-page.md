---
id:
title: Fold the release-numbered browser-driver pages into one current page
status: proposed
requirement: REQ-004
release: <next>
milestone:
branch: task/TSK-nnn-wiki-browser-drivers
depends_on: []
scope: [wiki/pages/web-ui/checks/**, wiki/pages/testing/probes/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: librarian (0.7 release review)
approved_by:
---
## Goal
A tester finds how to drive the web UI in Chrome on one current page; lessons of past releases that still hold are kept, those the code has outgrown are archived.

## Acceptance criteria
- Given browser-drivers.md, browser-drivers-0-3.md and browser-drivers-0-6.md, when the task is done, then every lesson that still holds against the scripts in agents/tester/ and web/ appears once, in pages of at most 570 words, and web-ui/checks has at most 9 items.
- Given a page removed, when wiki/archive.md is read, then it is listed with the reason.

## Constraints
Check each lesson against the current scripts before keeping it; do not touch agents/tester/.

## Out of scope
Rules; code; the testers' scripts.

## Testing notes
Run one driver named by the page; the steps on the page work as written.

## Release notes
Wiki housekeeping only.

## Log
- 2026-11-19: proposed by the librarian in the 0.7 release review (investigation task, for the owner to approve for the next release).
