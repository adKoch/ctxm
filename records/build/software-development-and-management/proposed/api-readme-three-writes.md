---
id:
title: "Docs: the API README and the server's state still list two writes and the old join choice"
status: done in TSK-077
requirement: REQ-003
release: 0.3
milestone:
branch:
depends_on: [TSK-072]
scope: [docs/api/README.md, crates/server/src/state.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-072 worker
approved_by:
---
## Goal
Since TSK-072 the API (contract 0.2.0) has a third write, `setTemplateDescription`, and `composeTemplate` takes a
follow flag per source (ADR-017) in place of one join choice. Two texts outside TSK-072's scope still describe the
old API:
- `docs/api/README.md`: the operations table (line ~23) says compose is "copy: `compose_copy`, link: `compose_link`"
  and has no `setTemplateDescription` row; Security, "What it writes" (line ~124) says "Two operations write,
  nothing else"; the Errors table (line ~163) lacks `variable-clash`, `entry-clash` (409), `library-changed`,
  `unsaved-changes` (409), which `docs/api/openapi.yaml` now lists.
- The doc comment of `AppState` in `crates/server/src/state.rs` says the write lock keeps "the two writes (a
  compose, a resolution)" one at a time; the description save holds it too.
A reader of the README (the contract's prose) would think the page cannot change a description and would build the
old compose request. The behaviour is in `docs/api/openapi.yaml` and `wiki/pages/server/api-contract.md`.

## Acceptance criteria
```gherkin
Scenario: the API prose names every write and word the contract has
  Given docs/api/README.md and AppState's doc comment
  When a reader looks up what the API writes and which error words it answers
  Then they name composeTemplate with a follow flag per source, setTemplateDescription and resolveConflict, and the
    four new error words with their statuses
```

## Out of scope
- Any change of behaviour.
