---
id: TSK-092
title: "CLI: the template commands' records and code mark built where every other record is"
status: completed
requirement: REQ-004
release: 0.4
milestone: 1
branch: task/TSK-092-template-records-in-porcelain
depends_on: [TSK-083]
scope: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, crates/cli/src/commands/template/stored.rs, crates/cli/src/commands/template/stored/tests.rs, crates/cli/src/commands/apply/review.rs, wiki/pages/cli/porcelain.md, wiki/pages/cli/README.md]
wiki:
  - wiki/pages/cli/README.md   # the `template new`/`add` paragraph (says records are built in `template/stored.rs`): update it when moved
  - wiki/pages/cli/output-and-exit-codes.md   # the porcelain rules (ADR-014) the records follow
  - wiki/pages/testing/e2e.md   # the CLI e2e sandbox for the unchanged tests
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-083 worker
  - TSK-083 reviewer
approved_by: standing approval (corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/porcelain.md   # the record grammar: every field goes through `record`; modules and kinds; the page to update
- wiki/pages/cli/apply-review.md   # the review's marks and the `!! CAN RUN CODE` line that apply and template add must share

## Goal
TSK-083's scope held `crates/cli/src/porcelain/**` but not `crates/cli/src/porcelain.rs`, which declares the
porcelain modules and keeps `record` private. So the `added` and `stored` records of `ctxm template add` and
`template new` (and their `mark`) are built in `commands/template/stored.rs` with its own copy of `record`. Every
other record is built in the porcelain module, and the porcelain page says every field goes through its `record`:
two copies of the record grammar can drift. The same file also copies the review's `INDENT` and the
`!! CAN RUN CODE: <reasons>` line from `commands/apply/review.rs` (TSK-083 review), a second copy that could drift
from apply's wording. Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: one record grammar
  Given the CLI's porcelain records
  When the code that builds them is read
  Then every record, the template commands' included, is built by the porcelain module's record function, and the
    template commands print the same lines as before

Scenario: one code-mark line
  When the code that prints the CAN RUN CODE line under a file is read
  Then apply and template add use the same one, and both print the same lines as before

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and the existing CLI tests pass unchanged
```

## Constraints
- Behaviour unchanged.

## Out of scope
- New records or fields.

## Testing notes
- The existing CLI unit and e2e tests.

## Release notes
- None (internal).

## Log
- 2026-11-02: triaged by the Leader from proposed/template-records-outside-porcelain.md (TSK-083 worker and
  reviewer): a correction (behaviour unchanged, one worker session, serves 0.4). Standing approval. Milestone 1,
  wave 4, beside TSK-091 (no shared code). Librarian references before dispatch.
- 2026-11-02: librarian batch d73b2df set wiki: and Must read. Dispatched to worker (worktree), milestone 1 wave 4.
- 2026-11-02: submitted af0fa0a (build, lint, test, check-wiki ok; no test changed).
- Wiki: must-read wiki/pages/cli/porcelain.md — every field goes through `record`, which escapes it with the core's `escaped`; the module is split by what the records describe (new `porcelain/authored.rs`, page updated)
- Wiki: must-read wiki/pages/cli/apply-review.md — marks are the core's `CodeRisk` words, and only changes that can run code get `!! CAN RUN CODE`; template add now uses the review's own line
- Wiki: updated wiki/pages/cli/porcelain.md (layout entry for authored.rs and code_mark; dropped the "built in commands/template/stored.rs"; tests list)
- Wiki: updated wiki/pages/cli/README.md (records now point to porcelain.md; 561 → 558 words)
- Wiki: saved ~5 min (wiki/pages/cli/porcelain.md) | cost ~0 min
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3 (resumed after a usage limit): PASS on af0fa0a (non-blocking: `impl Added { last_of }` lives apart from `Added`; apply-review.md does not say template add reuses `code_mark`).
- Wiki: must-read wiki/pages/cli/porcelain.md — every field goes through `record`, which escapes it with the core's `escaped`; the module is split by what the records describe (used to check the new `porcelain/authored.rs` and the page's layout entry)
- Wiki: must-read wiki/pages/cli/apply-review.md — only created or modified files that can run code get `!! CAN RUN CODE` (marks follow `ApplyPlan::code_running_changes`); used to confirm `code_mark` keeps the empty-risks → no line behaviour for both callers
- Wiki: read wiki/pages/cli/README.md
- Wiki: saved ~5 min (wiki/pages/cli/porcelain.md) | cost ~0 min
- 2026-11-02: worker merged main (TSK-091) into the branch, 48dab74; text conflict in wiki/pages/cli/README.md resolved keeping both sides (552 words); minimal tier passes.
- Wiki: updated wiki/pages/cli/README.md (merge resolution)
