---
id: TSK-101
title: "Fix: a template save refuses a merge type its target's format cannot use"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-101-refuse-unsupported-merge-type
depends_on: []
scope: [crates/core/src/library/author/**, crates/core/src/handler.rs, crates/core/src/library/error.rs, crates/core/src/apply/targets.rs, crates/core/src/library/tests.rs, crates/core/src/library/tests/author*.rs, tests/e2e/tests/cli_template*.rs, docs/cli.md, wiki/pages/core/library/writes/authoring.md, wiki/pages/core/formats/README.md]
wiki:
  - wiki/pages/core/formats/README.md   # FormatHandler, which handler takes which merge type (the one rule apply uses)
  - wiki/pages/core/library/template-toml.md   # flattening already refuses an unknown merge type; keep the two distinct
  - wiki/pages/cli/template-command.md   # `template add` surface and exit 1 on refusal
  - wiki/pages/cli/output-and-exit-codes.md   # exit code and message form of a refusal
  - wiki/pages/server/template-editor-api.md   # the draft check runs the save's steps; no change expected
  - wiki/pages/testing/e2e.md   # the one CLI e2e test
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - milestone 2 test 0.4 (tester)
approved_by: adam koc (chat, 2026-11-05 — "Refuse at save (Recommended)")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/writes/authoring.md   # the planner and its refusals (`AuthorError`); closest model, where the new refusal belongs
- wiki/pages/core/formats/text-and-whole-file.md   # which merge types the plain handlers take (replace, text-merge)

## Goal
A template save, from the web editor or the CLI, is refused when an entry's merge type is one its target's format
handler cannot apply, for example `append` on a `.md` target. Today the save accepts it and `ctxm apply` fails later
("the markdown handler does not support the merge type `append`"). Because the editor's draft check runs the save's
own steps, the refusal shows there before Save (owner, 2026-11-05).

## Acceptance criteria
```gherkin
Scenario: an unsupported pair is refused when planned
  Given a new template or an edit with an entry whose merge type its target's format does not support, such as append on CLAUDE.md
  When it is planned
  Then nothing is planned and the refusal names the entry, its target and the merge type

Scenario: supported pairs still save
  Given entries with markdown-merge on a .md target, toml-merge on a .toml target, replace and text-merge on any file
  When they are planned
  Then they are planned as before

Scenario: the CLI refuses it
  When I run ctxm template add with a merge type the file's target cannot use
  Then it exits 1 with the reason and nothing is written

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and templates already stored stay readable
```

## Constraints
- The core does no IO (ADR-002). The supported pairs are the ones apply uses, from one rule (no second list).
- The server and the web page need no change; their check and save answers follow the core.

## Out of scope
- Changing which merge types a format supports.

## Testing notes
- Core unit tests; one CLI e2e test.

## Release notes
- A template save refuses a merge type its file's format cannot use (for example `append` on a Markdown file).

## Log
- 2026-11-05: written by the Leader from the owner's answer ("Refuse at save (Recommended)") to the milestone 2
  tester's observation. Beside TSK-099 and TSK-100 (no shared files). Librarian references before dispatch.
- 2026-11-05: librarian batch 3f2c386 set wiki: and Must read. Scope extended by the Leader (librarian gap): crates/core/src/handler.rs (holds the apply-side rule), wiki/pages/core/formats/README.md (no page lists the supported pairs). authoring.md is at 572 words. Dispatched to worker (worktree), milestone 2 wave 9.
- 2026-11-05: Exception (worker, before any commit): the refusal needs a variant outside scope. Leader's decision: option 1, crates/core/src/library/error.rs added (an EntryProblem variant; server answers 422 library-error as for an unknown merge type, no server change). crates/core/src/apply/targets.rs also added so apply calls the same handler rule in this task (one rule, constraint). handler.rs may reach ~201 lines (soft limit), noted for the reviewer.
- 2026-11-05: submitted e491d0a (build, lint, format, test, check-wiki ok; cli_template_refusals 8 passed). The worker's first worktree was gone; it committed in agents/worker/tmp-task/wt (remove after merge). Scope extended by the Leader: crates/core/src/library/tests.rs (one `mod` line for the new test file). AC 2's "text-merge" is the Leader's slip: no such merge type exists; the test uses the real plain-text types.
- Wiki: must-read wiki/pages/core/library/writes/authoring.md — every refusal happens in the planner's check before anything is planned, and flattening over the `PlannedStore` refuses an unknown merge type; the new check runs right after it over the same store.
- Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole-file offers only replace/skip-if-exists, and plain text adds append/prepend/append-unique; a merge type a handler lacks returns `HandlerError::UnsupportedMergeType` naming the target and merge type, which the new entry problem carries.
- Wiki: read wiki/pages/core/formats/README.md, wiki/pages/testing/e2e.md, wiki/guidelines.md
- Wiki: updated wiki/pages/core/library/writes/authoring.md — new refusal line (now 598 of 600 words; the next addition needs a split)
- Wiki: updated wiki/pages/core/formats/README.md — `check_merge_type` is the one rule apply and save use; the handler comes from `handler_for`
- Wiki: saved ~5 min (wiki/pages/core/library/writes/authoring.md) | cost ~10 min (no page says AuthorError is matched exhaustively in server/api/refusal.rs, or that EntryProblem falls into the server's wildcard; that is what led to my earlier scope exception)
- 2026-11-05: to reviewer, review round 1/3.
- 2026-11-05: review round 1/3: PASS on e491d0a (non-blocking: two wiki wording points; template-toml.md:54-55 and the stub's "server's order" claim now slightly out of date — the stub does not refuse an unsupported pair).
- Wiki: must-read wiki/pages/core/library/writes/authoring.md — every refusal happens in the planner's check before anything is planned, and flattening runs over the `PlannedStore`. I used this to confirm the new check sits in `check_reads` over the same store.
- Wiki: must-read wiki/pages/core/formats/text-and-whole-file.md — whole-file offers only replace/skip-if-exists; plain text adds append/prepend/append-unique. I used this to check the supported and refused pairs in the tests (binary append is refused as whole-file).
- Wiki: read wiki/pages/core/formats/README.md, wiki/pages/core/library/template-toml.md, wiki/pages/server/template-editor-api.md, wiki/pages/cli/template-command.md, .claude/rules/clean-code.md
- Wiki: missing — no page says that every handler's `combine` refuses only on `Some(merge type)`. I had to read four handlers to confirm the apply change keeps behaviour.
- Wiki: saved ~5 min (wiki/pages/core/library/writes/authoring.md) | cost ~5 min (whether `combine` with no merge type can refuse)
