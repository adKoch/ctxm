---
id: TSK-117
title: "CLI: template add with a missing path names the missing path"
status: completed
requirement: REQ-005
release: 0.5
milestone: 2
branch: task/TSK-117-template-add-missing-path
depends_on: [TSK-109]
scope: [crates/cli/src/commands/template/add/**, tests/e2e/tests/cli_template_refusals.rs, wiki/pages/cli/template-command.md]
wiki:
  - wiki/pages/cli/output-and-exit-codes.md   # exit 1 and message style for usage errors
  - wiki/pages/testing/probing-refusals.md   # how refusals are probed ("nothing written")
  - wiki/pages/testing/e2e.md   # how the CLI e2e tests are built
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - milestone 2 test 0.5 (tester)
approved_by: adam koc (chat, 2026-11-10 — "Yes, in 0.5 (Recommended)")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/template-command.md   # how `template add` tells a file from a folder and refuses; the model to extend

## Goal
`ctxm template add <name> <missing path>` says "adding a file needs --target and --merge-type", which misleads when
the path does not exist. It should say the path does not exist (exit 1 and nothing written stay as they are).

## Acceptance criteria
```gherkin
Scenario: a missing path is named
  When I run ctxm template add base ./no-such-thing
  Then it exits 1, says that ./no-such-thing does not exist, and the library is unchanged
```

## Release notes
- (see Goal)

## Log
- 2026-11-10: written by the Leader from the proposed item after the owner's "Yes, in 0.5 (Recommended)". Librarian references before dispatch.
- 2026-11-10: librarian batch 8e82dab set wiki: and Must read. Dispatched to worker (worktree).
- 2026-11-10: worker submission 7b9c33e; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/cli/template-command.md — the command chooses file or folder with `fs::metadata` and refuses a file without options with "adding a file needs --target and --merge-type", exit 1. That was the place the new check had to come before.
  Wiki: updated wiki/pages/cli/template-command.md — new bullet: a missing path is refused first, before any option check; a path that cannot be checked goes on to the read. `reviewed:` set to 2026-11-10.
  Wiki: saved ~5 min (wiki/pages/cli/template-command.md)
- 2026-11-10: review round 1/3 PASS (suggestion: the test name a_missing_or_unreadable_file_is_refused is stale; no e2e reaches the `cannot read` error — left for the final test's scope review). Merged into main.
  Wiki: must-read wiki/pages/cli/template-command.md — the command chooses file or folder with `fs::metadata` on the named path, and refuses a file without options with "adding a file needs --target and --merge-type". That is the place the new check had to come before, and the page's new bullet says so correctly.
  Wiki: read wiki/pages/cli/template-command.md
  Wiki: saved ~3 min (wiki/pages/cli/template-command.md)
