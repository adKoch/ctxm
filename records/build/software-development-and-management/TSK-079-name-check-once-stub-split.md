---
id: TSK-079
title: "Corrections: the server's template-name check written once; the stub's library file split"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-079-name-check-once-stub-split
depends_on: [TSK-078]
scope: [crates/server/src/api/description.rs, crates/server/src/api/template.rs, web/stub/library.ts, web/stub/*.ts, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/server/**]
wiki:
  - wiki/pages/core/library/editing-descriptions.md   # the description save's refusal order (stale, unknown template, unsaved); the stub must keep it
  - wiki/pages/testing/probes/server-probes.md   # one hostile construct per refusal test, because the guard order hides later checks
  - wiki/pages/web-ui/screens/structure.md   # layout of web/ and the conventions for stub and tests
  - wiki/pages/server/guard.md   # the request guard's check order, which runs before any name check
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-078 worker
  - TSK-078 reviewer
approved_by: standing approval (corrections)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/server/api-contract.md   # the name rule per operation ('A template name is checked' bullet) and the description save; 598 words, trim before adding. TSK-078 trims dropped two facts to put back when you edit it: the description save answers `invalid-name` first, before its other refusals (TSK-077), and the intro should say the contract came before the server and the UI (TSK-018/019/020)
- wiki/pages/server/local-server.md   # 'Conventions' last bullet says compose and the description save use `check_storable` and `getTemplate` `check_relative`: stale since TSK-078 (`template::check_name` for getTemplate and previewTemplate; description.rs has its own copy) and the thing this task changes; 600 words, trim before adding. `agents/reviewer/server-template-name-checks.md` says which check each operation uses today (getFragment keeps `check_relative`)
- wiki/pages/web-ui/checks/stub-and-tests.md   # 'The stub' section lists the stub's files and what they refuse (the `.git`-only read rule, the description save); 598 words, trim before adding. Update its file list after the split and put back the advice dropped in TSK-078: name the made-up templates apart

## Goal
The server checks a template name in one place for every template operation, so a later change to the rule cannot
miss a copy (proposed `server-template-name-check-twice`); and `web/stub/library.ts` is back under the 200-line
limit, split into files that each do one job (proposed `stub-library-file-size`).

## Acceptance criteria
```gherkin
Scenario: one name check
  Given the server's template operations
  When I look for where a template name is checked
  Then there is one function for it, and every operation answers as before

Scenario: the stub's files are within the limits
  Given web/stub/
  When I count each file's lines
  Then none is over 200, and the stub serves the same answers as before

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, including check-api and the Vitest tests on the stub
```

## Constraints
- Wiki: api-contract.md, local-server.md and stub-and-tests.md are at about 600 words: trim before adding, and bring back the facts the Must read lines name.
- Behaviour unchanged: the same answers, refusals and refusal order on the server and the stub.

## Out of scope
- Any new check or answer.

## Testing notes
- The contract tests, the e2e server tests and the Vitest tests on the stub.

## Release notes
- None (internal clean-up).

## Log
- 2026-11-01: written by the Leader from proposed `server-template-name-check-twice` (TSK-078 worker) and
  `stub-library-file-size` (TSK-078 reviewer). Correction, standing approval. Milestone 2, wave 5. Librarian
  references before dispatch.
- 2026-11-01: librarian batch 142667c set `wiki:` and Must read (with the TSK-078 reviewer's dropped facts and the stale local-server.md name-check line). Flag: the three Must read pages are at about 600 words (Leader: a Constraints line). Dispatched to worker (worktree), milestone 2 wave 5.
- 2026-11-01: submission e1237f5 (one `template::check_name` used by getTemplate, previewTemplate and the description
  save; stub library.ts 252 → 172 lines, split into stub-templates.ts, compose-clash.ts, template-names.ts; wiki facts
  restored; checks pass). Worker's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — the 'A template name is checked' bullet and the two facts lost in TSK-078 (description save answers invalid-name first, TSK-077; contract written before server and UI, TSK-018/019/020). Both are back.
  Wiki: must-read wiki/pages/server/local-server.md — the last Conventions bullet was out of date (getTemplate `check_relative`). It now names `api::template::check_name` for getTemplate/previewTemplate/setTemplateDescription, compose in the core, getFragment `check_relative`.
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — 'The stub' section listed library.ts as the whole library side. It now lists the four files.
  Wiki: read wiki/guidelines.md (600-word limit)
  Wiki: also used agents/reviewer/server-template-name-checks.md
  Wiki: updated wiki/pages/server/local-server.md, wiki/pages/server/api-contract.md, wiki/pages/web-ui/checks/stub-and-tests.md
  Wiki: saved ~5 min (agents/reviewer/server-template-name-checks.md) | cost ~5 min (finding which advice TSK-078 dropped from stub-and-tests.md, in git history)
- 2026-11-01: dispatched to reviewer, review round 1.
- 2026-11-01: review round 1 PASS on e1237f5 (server and stub behaviour unchanged; stub files under 200 lines).
  Non-blocking: api-contract.md trims dropped three small examples (next librarian batch); api-contract.md:17 could be
  read as compose using the server function (local-server.md is exact). Reviewer updated its note
  agents/reviewer/server-template-name-checks.md. Reviewer's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — the 'A template name is checked' bullet, plus the two facts TSK-078 dropped (invalid-name first for the description save, TSK-077; contract before the server and the UI, TSK-018/019/020). I checked that both are restored.
  Wiki: must-read wiki/pages/server/local-server.md — the last Conventions bullet was stale (`getTemplate` `check_relative`). I checked the new text against the code: template.rs:73, library.rs:140, description.rs:39, fragment.rs:46.
  Wiki: must-read wiki/pages/web-ui/checks/stub-and-tests.md — 'The stub' section's file list and the description save's order (malformed name, `readAt`, unknown template). I checked both against `library.ts` `describe`.
  Wiki: read wiki/guidelines.md (600-word limit, front matter), wiki/pages/core/library/editing-descriptions.md (refusal order)
  Wiki: also used agents/reviewer/server-template-name-checks.md
  Wiki: saved ~5 min (agents/reviewer/server-template-name-checks.md)
- 2026-11-01: merged into main.
