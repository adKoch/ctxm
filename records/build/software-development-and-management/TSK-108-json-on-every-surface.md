---
id: TSK-108
title: "JSON merge types and warnings in the CLI docs, API contract and web editor"
status: submitted
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-108-json-on-every-surface
depends_on: [TSK-105]
scope: [docs/cli.md, docs/api/**, crates/server/src/api/**, crates/cli/src/porcelain/**, web/src/lib/api/types.ts, web/src/lib/api/project-types.ts, web/src/lib/template-editor/draft.ts, web/stub/author-checks.ts, web/tests/**, tests/e2e/tests/cli_apply*.rs, wiki/pages/cli/**, wiki/pages/server/**, wiki/pages/web-ui/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved", plan "Approved")
---
## Must read

## Goal
Everywhere a user picks a merge type or reads a warning, `json-merge` and `json-override` and the invalid-JSON
warnings exist as the TOML ones do: the template editor's merge-type choice, the API contract and stub, the CLI's
review, porcelain and docs (REQ-005 §1.1).

## Acceptance criteria
```gherkin
Scenario: the editor offers the JSON merge types
  Given the web template editor with a file targeted at .claude/settings.json
  When I choose its merge type
  Then json-merge and json-override are offered and a save with either is accepted

Scenario: the CLI accepts and reports them
  When I run ctxm template add with --merge-type json-override on a .json target, then apply the template
  Then both succeed, and an invalid JSON side is reported as a warning in the review and in --porcelain

Scenario: the contract says so
  When scripts/check.sh runs
  Then the API contract, the client types and the stub list the JSON merge types and warning kinds, and every check passes
```

## Constraints
- An API contract change (new enum values) is shown to the owner before merging, as 0.3.0 was.
- REQ-002 §3 and REQ-003 §3 stay (CSP, token, hostile names shown safely, 400 px).

## Out of scope
- The merge itself (TSK-105..107).

## Testing notes
- Web client and stub tests, one CLI e2e test, the API check.

## Release notes
- The template editor and the CLI offer `json-merge` and `json-override`.

## Log
- 2026-11-09: written by the Leader from REQ-005. Wave 2, milestone 1, beside TSK-106 and TSK-109 (docs/cli.md is
  shared text with TSK-109: different sections).
