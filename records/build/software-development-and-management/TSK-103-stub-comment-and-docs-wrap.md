---
id: TSK-103
title: "Corrections: the stub's comment says which checks it repeats; docs/web-ui.md prose rewrapped"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-103-stub-comment-and-docs-wrap
depends_on: [TSK-101]
scope: [web/stub/author-checks.ts, docs/web-ui.md, wiki/pages/server/template-editor-stub.md]
wiki:
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - librarian (0.4 release review)
  - TSK-098 reviewer
approved_by: standing approval (corrections)
---
## Goal
The head comment of `web/stub/author-checks.ts` lists "merge types" among the checks the stub repeats in the server's
order, and does not say that the target-support check (a merge type its target's format cannot use, TSK-101) is not
repeated (TSK-102 was canceled so the rule is not copied). A reader expects the stub to refuse that pair. Also,
`docs/web-ui.md:38` holds TSK-098 prose of 191 characters, not rewrapped to the 120 columns around it. Behaviour
stays the same.

## Acceptance criteria
```gherkin
Scenario: the stub's comment is true
  When the head comment of web/stub/author-checks.ts is read
  Then it names the checks the stub repeats and says the target-support check is the server's only

Scenario: the docs read evenly
  When docs/web-ui.md is read
  Then its prose wraps at 120 columns as around it, with the same words

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- Comment and docs only; no code change.

## Out of scope
- What the stub refuses.

## Testing notes
- `scripts/check.sh`.

## Release notes
- None (internal).

## Log
- 2026-11-05: triaged by the Leader from proposed/stub-comment-merge-type-support.md (librarian, 0.4 release review)
  and the TSK-098 review nitpick on docs/web-ui.md:38: a correction, comment and docs only. Standing approval.
  Runs beside final testing (no behaviour change). wiki: none needed (no page describes these lines; the librarian's
  release batch already wrote template-editor-stub.md).
- 2026-11-05: submitted 7635f75 (check.sh pass). Scope extended by the Leader: wiki/pages/server/template-editor-stub.md (its sentence about the comment became stale).
- Wiki: must-read none — the task has no Must read
- Wiki: read wiki/pages/server/template-editor-stub.md
- Wiki: updated wiki/pages/server/template-editor-stub.md
- Wiki: saved ~3 min (wiki/pages/server/template-editor-stub.md)
- 2026-11-05: to reviewer, review round 1/3.
- 2026-11-05: review round 1/3: PASS on 7635f75 (note: five other docs/web-ui.md lines were already over 120 columns; out of scope).
- Wiki: must-read none — the task has no Must read
- Wiki: read wiki/pages/server/template-editor-stub.md
- Wiki: saved ~2 min (wiki/pages/server/template-editor-stub.md)
