---
id: TSK-169
title: "A template taken out always leaves the project"
status: proposed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-169-template-leaves
depends_on: [TSK-167]
scope: [to be set when written: core unapply (remaining, given_back), cli unapply review wording, docs, wiki]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-155 reviewer
approved_by: adam koc (chat, 2026-11-18 — REQ-009 amendment 1, "a")
---
## Goal
When one template is taken out of several, it always leaves the project: a file only it wrote that the owner edited
or deleted stays as the owner left it and is no longer managed, and the template's parts never come back on a later
update (REQ-009 §6.2).

## Log
- 2026-11-18: goal written by the Leader from the owner's answer; written in full after TSK-167 (both touch core
  unapply).
- 2026-11-18: also carries proposed/own-layer-on-unapply.md (from TSK-167): unapplying every template must leave only the own parts (REQ-009 §2a.8); both touch core unapply.
