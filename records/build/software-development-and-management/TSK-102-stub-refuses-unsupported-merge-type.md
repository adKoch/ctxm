---
id: TSK-102
title: "Web stub: refuse a merge type its target's format cannot use, as the server does"
status: canceled
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-102-stub-refuses-unsupported-merge-type
depends_on: [TSK-101]
scope: [web/stub/author-checks.ts, web/stub/author-request.ts, web/tests/client-authoring.test.ts, wiki/pages/server/template-editor-api.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/core/library/template-toml.md]
wiki:
  - wiki/pages/web-ui/template-editor/sending.md   # how the stub's invalid-name refusal mirrors the core's library-error (TSK-096), the model for the wording
  - wiki/pages/core/formats/README.md   # which handler takes which merge type (the rule the stub should follow)
  - wiki/pages/web-ui/contract.md   # the stub follows docs/api/openapi.yaml; the 422 library-error answer
  - wiki/pages/core/library/writes/authoring.md   # the server's refusal this stub copies (TSK-101)
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-101 reviewer
approved_by: standing approval (corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/server/template-editor-api.md   # save/check order of refusals and "The stub" section (in scope); closest model
- wiki/pages/web-ui/checks/stub-and-tests.md   # how the stub and its client tests are laid out (in scope)
- wiki/pages/core/library/template-toml.md   # the page whose handler-support statement is corrected (in scope)

## Goal
Since TSK-101 the server refuses a template save or check whose entry has a merge type its target's format cannot use
(for example `append` on a `.md` target) with `422 library-error`. The contract stub still accepts it, while
`web/stub/author-checks.ts` says it refuses "in the server's order", so tests and the Vite dev server see a different
answer from the contract. Also, wiki/pages/core/library/template-toml.md says handler support is checked only in
`combine`, which since TSK-101 is no longer true (a save checks it too). The page's behaviour against the real server
does not change.

## Acceptance criteria
```gherkin
Scenario: the stub refuses an unsupported pair as the server does
  Given a template save, create or check on the stub with append on CLAUDE.md
  When it is answered
  Then the answer has the server's status and word, nothing is stored, and a supported pair is still accepted

Scenario: the pages say what is checked where
  When template-toml.md and the stub pages are read
  Then they say a save checks handler support as apply does

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- The server and the page do not change. API contract 0.3.0.

## Out of scope
- Which merge types a format supports.

## Testing notes
- Stub tests through the client; `scripts/check.sh`.

## Release notes
- None (internal).

## Log
- 2026-11-05: triaged by the Leader from TSK-101 review note 3: a correction (the page's behaviour unchanged; the
  stub follows the contract), one worker session, serves 0.4. Standing approval. Beside TSK-100 (no shared files).
  Librarian references before dispatch.
- 2026-11-05: librarian batch 45b8ff8 flagged that the stub has no format handlers, so refusing the pair needs a stub-side table of supported merge types — a second copy of the rule TSK-101 keeps once. Leader's decision: canceled. The stub's gap stays and is documented (the page always follows the real server); the template-toml.md wording goes to the librarian's release maintenance batch.
