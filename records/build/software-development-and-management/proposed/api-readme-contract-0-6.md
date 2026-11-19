---
id:
title: "docs/api/README.md still describes contract 0.5.0"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-162]
scope: [docs/api/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-162 worker
approved_by:
---
## Goal
TSK-162 moved `docs/api/openapi.yaml` to contract 0.6.0 (release 0.7), but `docs/api/README.md` was outside its
scope. The README's title still says "contract 0.5.0, release 0.6" (`wiki/pages/server/api-contract.md` says the title
moves with `info.version`); its operations table lacks `getDraftPreview` (`GET /projects/draft?project=`, core
`draft::read_draft`, `draft::preview_draft`, CLI `draft show`); its error table lacks `no-draft` and
`draft-unreadable` (409), which the contract's `Error.error` says the README gives the status of; and nothing there
says `getIncoming` now plans a project with several templates instead of refusing it. A reader of the README gets the
0.6 API.

## Out of scope
The contract and the server's behaviour.
