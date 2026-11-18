---
id:
title: "The server's incoming comment says `ctxm update` refuses several templates"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: []
scope: [crates/server/src/api/incoming.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-166 reviewer
approved_by:
---
## Goal
`crates/server/src/api/incoming.rs:61` reads "One template per project in 0.1, as `ctxm update` refuses others."
Since TSK-156 `ctxm update` moves every template of a project, and since TSK-166 `ctxm update --all` does too, so the
comment's reason is no longer true. A reader takes the API's refusal for a mirror of the CLI's, which it no longer is.
Whether the API should keep refusing several templates is a REQ-009 server question for the Leader; this item is only
about the stale reason.

## Out of scope
The API's behaviour.
