---
id: TSK-131
title: "API: list and template answers say what a template inherits from"
status: completed
requirement: REQ-006
release: 0.6
milestone: 1
branch: task/TSK-131-template-lineage-api
depends_on: []
scope: [crates/core/src/library/mod.rs, crates/core/src/library/lineage.rs, crates/core/src/library/lineage/**, crates/core/src/library/tests.rs, crates/core/src/library/tests/**, crates/server/src/api/library.rs, crates/server/src/api/template.rs, crates/server/tests/contract/library.rs, crates/server/tests/contract/lineage.rs, crates/server/tests/contract/main.rs, crates/server/tests/contract/schema.rs, docs/api/openapi.yaml, docs/api/README.md, wiki/pages/core/library/**, wiki/pages/server/**]
wiki:
  - wiki/pages/core/library/flattening.md   # how links resolve, cycles and missing templates (indirect links, diamond)
  - wiki/pages/core/library/storage-and-pins.md   # how the library is read; the problems the list already reports
  - wiki/pages/server/local-server.md   # crates/server layout and conventions for the list and template handlers
  - wiki/pages/server/server-tests.md   # contract tests and the schema check of every reply
  - wiki/pages/core/library/writes/README.md   # what writes forked-from, to build the test libraries
  - wiki/pages/development/scripts.md   # check.sh and the API description check
  - wiki/pages/development/merge-and-check-recipes.md   # worktree recipes for running the checks
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-16 — REQ-006 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/library/template-toml.md   # `link` and `forked-from` as stored; the closest model for a port-level read of the manifest
- wiki/pages/server/api-contract.md   # the contract: closed objects, adding fields, openapi checked against replies
- wiki/pages/core/library/joining.md   # forked-from format `<template>@<commit>`, written by join by copy

[tester]
- wiki/pages/server/server-tests.md   # how replies are observed and checked over HTTP

## Goal
The library list answer and the template answer of the local API say, for each template, which templates it
inherits from and how: a direct link, an indirect link (with the template it comes through), or a forked-from source.
This gives the web UI (TSK-132) what it needs without parsing descriptions.

## Acceptance criteria
```gherkin
Scenario: direct and indirect links
  Given game-code links agents-metawork, and agents-metawork links agents-base
  When the client asks for the library list and for the template game-code
  Then both answers list agents-metawork as direct and agents-base as indirect via agents-metawork

Scenario: reached both ways
  Given a template that links agents-base directly and also links agents-metawork, which links agents-base
  When the client asks for it
  Then agents-base is listed once, as direct

Scenario: forked-from sources
  Given a template made by joining two templates by copy, one of which was later deleted
  When the client asks for it
  Then both sources are listed as forked, and the deleted one is marked as not in the library

Scenario: nothing to list, and a broken template
  Given a template with no links and no forked-from sources, and a template whose template.toml cannot be read
  When the client asks for the library list
  Then the first has an empty lineage, and the second is still listed with its problem as before

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and the API description matches the answers
```

## Constraints
- No change to the `template.toml` format (REQ-006 §3).
- Existing fields of both answers keep their names and meaning; lineage is added.
- A link cycle or a missing linked template never makes the list answer fail; it is reported as the library
  already reports such problems.

## Out of scope
- Any web UI change (TSK-132).
- Filtering or searching by lineage (REQ-006 §2a.5).
- CLI output.

## Testing notes
- Observe through the local API: the library list and the template answers for a library with linked chains, a
  diamond (reached both ways), a fork with a deleted source, and a template with nothing to list.

## Release notes
- The local API says which templates each template links directly, through another template, or was forked from.

## Log
- 2026-11-16: references set by the librarian (490aaa4). Dispatched to worker on task/TSK-131-template-lineage-api from e9df33a.
- 2026-11-16: submission 8f7ffff. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/library/template-toml.md — `forked-from` is an array in `[template]`, recorded and never followed, and unknown keys are refused; so lineage reads the parsed `Manifest` and does not walk fork sources.
  Wiki: must-read wiki/pages/server/api-contract.md — objects are closed in the contract tests (a field the contract lacks fails), so `lineage` had to be added to the schemas and to `required`.
  Wiki: must-read wiki/pages/core/library/joining.md — forked-from format `<template>@<commit>`, at the pinned commit; used to split at the last `@` and to expect the pre-compose HEAD in the contract test.
  Wiki: read wiki/pages/core/library/flattening.md, wiki/pages/core/library/storage-and-pins.md, wiki/pages/server/local-server.md, wiki/pages/server/server-tests.md, wiki/pages/development/merge-and-check-recipes.md, wiki/guidelines.md
  Wiki: created wiki/pages/core/library/lineage.md
  Wiki: updated wiki/pages/core/library/README.md, wiki/pages/core/library/joining.md, wiki/pages/server/api-contract.md (a field added to an answer moves the minor version), wiki/pages/server/local-server.md (lineage_answer shared by both handlers)
  Wiki: missing — the glossary has no term for what a template inherits from (lineage/ancestor); outside my scope
  Wiki: saved ~10 min (wiki/pages/server/server-tests.md: closed objects and that the server reads HEAD on each request, so a test can commit after `Served::start`)
- 2026-11-16: review round 1: CHANGES REQUESTED (1 blocking: lineage misses cycles between templates already listed). Back to worker, review round 1/3.
  Wiki: must-read wiki/pages/core/library/template-toml.md — `forked-from` is recorded and never followed, so the lineage correctly does not walk fork sources' links.
  Wiki: must-read wiki/pages/server/api-contract.md — the contract tests treat objects as closed, so `lineage` had to be added to `TemplateSummary`/`Template` `required`; checked that it is.
  Wiki: must-read wiki/pages/core/library/joining.md — forked-from is `<template>@<commit>` at the pinned commit; checked that it is split at the last `@` and that the contract test expects the HEAD from before the compose.
  Wiki: read wiki/pages/core/library/flattening.md (via flatten.rs), wiki/pages/core/library/storage-and-pins.md, wiki/pages/server/local-server.md, wiki/guidelines.md
  Wiki: also used crates/core/src/library/flatten.rs as the reference for how cycles are found
  Wiki: missing — flattening.md does not say that a walk which dedupes nodes before recursing hides cycles; saved as /home/adam/projects/context-manager/agents/reviewer/graph-walk-dedupe-hides-cycles.md for the librarian
  Wiki: saved ~5 min (wiki/pages/core/library/joining.md: forked-from format)
- 2026-11-16: round-1 fixes submitted, f6f5b99. Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/core/library/template-toml.md — `forked-from` is recorded and never followed, so fork sources are not walked (no change this round).
  Wiki: must-read wiki/pages/server/api-contract.md — the contract checks each reply's schema; the new contract test checks the twins reply against `previewTemplate` the same way.
  Wiki: must-read wiki/pages/core/library/joining.md — a diamond is included once (ADR-003); `walked` keeps that while every link is still followed so cycles can be found.
  Wiki: also used wiki/pages/core/library/flattening.md — a template is marked included only after it is walked, and cycles are checked against the stack first; the fix copies this.
  Wiki: updated wiki/pages/core/library/lineage.md — new paragraph on why listing and walking are kept apart (with the missed-cycle shape), Tests line corrected, `covers` now includes lineage_problems.rs
  Wiki: saved ~5 min (wiki/pages/core/library/flattening.md)
- 2026-11-16: review round 2: PASS. Merged into main.
  Wiki: must-read wiki/pages/core/library/template-toml.md — `forked-from` is recorded and never followed; checked that fork sources are still not walked after the fix.
  Wiki: must-read wiki/pages/server/api-contract.md — the contract tests check every reply's schema; the new `twins` and `diamond` tests read their replies through `contract().check`.
  Wiki: must-read wiki/pages/core/library/joining.md — a diamond is included once (ADR-003); checked that `walked` keeps this, and that the shared template is listed once, reached through the first template that links it.
  Wiki: also used crates/core/src/library/flatten.rs (`included` is set after a template is walked, and the stack is checked first) as the reference for the fix
  Wiki: read wiki/pages/core/library/lineage.md (updated)
  Wiki: saved ~5 min (my own note /home/adam/projects/context-manager/agents/reviewer/graph-walk-dedupe-hides-cycles.md, from round 1)
