---
id: TSK-108
title: "JSON merge types and warnings in the CLI docs, API contract and web editor"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-108-json-on-every-surface
depends_on: [TSK-105]
scope: [docs/cli.md, docs/api/**, crates/server/src/api/**, crates/cli/src/porcelain/**, web/src/lib/api/types.ts, web/src/lib/api/project-types.ts, web/src/lib/template-editor/draft.ts, web/stub/author-checks.ts, web/tests/**, tests/e2e/tests/cli_apply*.rs, wiki/pages/cli/**, wiki/pages/server/**, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/server/template-editor-api.md   # the editor's API: check and save, the problem kinds it returns
  - wiki/pages/web-ui/template-editor/sending.md   # what a draft sends, merge type choice
  - wiki/pages/web-ui/template-editor/checked.md   # the checks before a save and their warnings
  - wiki/pages/cli/porcelain.md   # the --porcelain records and fields
  - wiki/pages/cli/apply-review.md   # the review where a warning shows
  - wiki/pages/cli/template-command.md   # --merge-type on template add
  - wiki/pages/core/library/writes/authoring.md   # EntryProblem::UnsupportedMergeType
  - wiki/pages/web-ui/checks/ui-testing.md   # how web tests run
  - wiki/pages/server/server-tests.md   # how server tests are written
  - wiki/pages/server/local-security.md   # hostile names shown safely (REQ-002 §3 stays)
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved", plan "Approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/merge-types.md   # the merge types per handler; the list the surfaces repeat
- wiki/pages/server/template-editor-stub.md   # the stub that lists merge types and check kinds
[worker, reviewer]
- wiki/pages/server/api-contract.md   # the contract and how a change to it is made and checked
- wiki/pages/web-ui/template-editor/README.md   # the editor screen and its parts
[tester]
- wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and how the UI is tested against it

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
- 2026-11-09: librarian batch 3e23980 set wiki: and Must read. core/history/ and cli/ hold 10 items: a new page there nests first (librarian flag).
- 2026-11-09: worker submission d80cc09 (API contract 0.3.0 → 0.4.0: owner before merge); to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/core/formats/merge-types.md — the JSON handler offers json-merge, json-override, replace, skip-if-exists; I used this list in docs/cli.md
  Wiki: must-read wiki/pages/server/template-editor-stub.md — the stub refuses only unknown merge type names, so it needed the JSON names added to its own list
  Wiki: must-read wiki/pages/server/api-contract.md — a new core word needs a matching value in openapi.yaml's enum and in docs/cli.md; check-api.sh validates it
  Wiki: must-read wiki/pages/web-ui/template-editor/README.md — `draft.ts` holds `MERGE_TYPES`, which the editor's merge-type select lists
  Wiki: read wiki/pages/web-ui/template-editor/checked.md, wiki/pages/cli/apply-review.md, wiki/pages/development/packaging/versions.md
  Wiki: updated wiki/pages/server/api-contract.md (where a new merge type or warning word must go, and the test that pins them), wiki/pages/server/template-editor-stub.md, wiki/pages/web-ui/template-editor/checked.md, wiki/pages/cli/apply-review.md, wiki/pages/cli/apply-command.md, wiki/pages/development/packaging/versions.md
  Wiki: saved ~10 min (api-contract.md, which lists the places a fixed word is repeated) | cost ~3 min (looking for where the contract version history is written down: development/packaging/versions.md)
- 2026-11-09: review round 1/3 PASS (notes: versions.md outside scope but description-only; two lines over 120 columns; cli.rs help text says "such as", left). Merge waits for the owner on API contract 0.4.0.
  Wiki: must-read wiki/pages/core/formats/merge-types.md — JSON (by extension) offers json-merge, json-override, replace, skip-if-exists; I checked docs/cli.md's per-format list against it
  Wiki: must-read wiki/pages/server/template-editor-stub.md — the stub refuses only unknown merge type names and does not apply the per-format rule (TSK-102 canceled), so the web save test only shows acceptance by name
  Wiki: must-read wiki/pages/server/api-contract.md — a new core word needs a matching value in openapi.yaml's enum as in docs/cli.md; used to find every surface the words must reach
  Wiki: must-read wiki/pages/web-ui/template-editor/README.md — draft.ts holds MERGE_TYPES, which the merge-type select lists
  Wiki: read wiki/pages/cli/apply-review.md, wiki/pages/development/packaging/versions.md, wiki/pages/web-ui/template-editor/checked.md
  Wiki: saved ~5 min (server/api-contract.md, which lists where fixed words are repeated) | cost ~3 min (searching for every file that repeats the merge-type and warning words; saved as a probe in /home/adam/projects/context-manager/agents/reviewer/fixed-words-surfaces.md)
- 2026-11-10: owner approved API contract 0.4.0 ("Approve 0.4.0 (Recommended)", after asking for context). Merged into main.
