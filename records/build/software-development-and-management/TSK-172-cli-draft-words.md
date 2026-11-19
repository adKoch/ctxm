---
id: TSK-172
title: "Correction: the CLI says when a kept file is no longer managed, prints draft content like diff, and names shared words once"
status: completed
requirement: REQ-009
release: 0.7
milestone: 3
branch: task/TSK-172-cli-draft-words
depends_on: [TSK-170, TSK-171]
scope: [crates/cli/src/commands/draft.rs, crates/cli/src/commands/draft/**, crates/cli/src/commands/apply.rs, crates/cli/src/commands/apply/drafted.rs, crates/cli/src/commands/apply/drafted/**, crates/cli/src/commands/status.rs, crates/cli/src/porcelain/draft.rs, crates/core/src/library/mod.rs, crates/core/src/lib.rs, tests/e2e/tests/cli_draft*.rs, tests/e2e/tests/cli_apply_draft*.rs, docs/cli.md, wiki/pages/cli/draft-command/**, wiki/pages/cli/apply-command/draft.md]
wiki:
  - wiki/pages/cli/apply-command/review.md   # the apply review the draft shares; where the kept/managed mark shows
  - wiki/pages/cli/porcelain.md   # fixed porcelain kinds and fields (ADR-014): new information only at the end
  - wiki/pages/core/history/ctxm-folder/own-layer.md   # the own layer and its words
  - wiki/pages/cli/library-and-config.md   # the library section name the CLI should define once
  - wiki/pages/core/history/ctxm-folder/draft.md   # what the draft holds and shows
  - wiki/pages/core/history/plans/dropped-files.md   # what happens to a file a dropped template leaves behind
  - wiki/pages/testing/e2e.md   # extending the draft and apply e2e tests
rounds: { review: 1/3, defect: 0/3 }
found_by: TSK-171 worker and reviewer; TSK-161 worker and reviewer; TSK-170 worker and reviewer
approved_by: standing approval (corrections: draft-show-content-escaping, shared-library-source-name, own-layer-word-shared; the "no longer managed" wording)
---
## Must read

[worker, reviewer]
- wiki/pages/cli/draft-command/README.md   # closest model: the draft commands, their "Words" section and the escaping note
- wiki/pages/cli/apply-command/draft.md   # the draft apply review that must show the same mark
- wiki/pages/core/history/ctxm-folder/draft-preview.md   # `PreviewFile::managed` and the marks of a merged file
- wiki/pages/cli/output-and-exit-codes.md   # one escaping function (ADR-014), shared with `diff`

[tester]
- wiki/pages/cli/draft-command/README.md   # read only the "Words" section: the wording the output must use

## Goal
The draft commands say what the core already knows and say it one way: a file a dropped template leaves behind is
shown as "kept as it is; no longer managed" in `ctxm draft show` and the draft's apply review (`PreviewFile::managed`,
TSK-171); `ctxm draft show <file>` prints content with the same escaping `ctxm diff` uses; the library section name
and the own layer's words are defined once in the CLI. Behaviour is otherwise unchanged.

## Acceptance criteria
```gherkin
Scenario: a dropped template's kept file
  Given a project with [game-code, nix], the owner's edit in a file only nix wrote, and a draft that removes nix
  When the owner runs ctxm draft show, and ctxm apply --dry-run
  Then the file is listed as kept as it is and no longer managed, in plain words and in porcelain as docs/cli.md
    describes

Scenario: content escaping as in diff
  Given an own fragment whose text has quotes, a backslash and a tab
  When the owner runs ctxm draft show CLAUDE.md
  Then the text prints as ctxm diff prints the same content

Scenario: one name each
  When the code is read
  Then the library section name and the own layer's words exist once in the CLI, used by draft, apply and status

Scenario: checks
  When scripts/check.sh runs
  Then every check passes, and the existing draft and apply e2e tests pass unchanged except for the new wording
```

## Constraints
- ADR-014: porcelain record kinds keep their fields; new information only as new fields at the end or new kinds,
  documented in docs/cli.md.
- One escaping function (ADR-014): the core's content escaping is reused, not repeated.

## Out of scope
- The server and web UI.

## Testing notes
- Extend the existing draft and apply e2e tests; one new case for the dropped template's kept file.

## Release notes
- `ctxm draft show` and the draft's review say when a file is no longer managed.

## Log
- 2026-11-19: triaged by the Leader from proposed/draft-show-content-escaping.md, shared-library-source-name.md,
  own-layer-word-shared.md, and the TSK-171 review note (the CLI does not read `PreviewFile::managed`); corrections
  with standing approval.
- 2026-11-19: references set by the librarian (5e047982). Dispatched to worker (parallel with TSK-162 and the other correction).
- 2026-11-19: submission f9255cfd. Leader accepts the wiki text edits outside scope (cli/porcelain.md, cli/output-and-exit-codes.md). Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/cli/draft-command/README.md — the Words section said line text used `escaped` only because `escaped_keeping_lines` was pub(crate); I made it public in the core and switched to it
  Wiki: must-read wiki/pages/cli/apply-command/draft.md — the draft review uses `file_lines` from the apply review on `UpdatedFile`, so the note needed a ReviewedFile wrapper
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — `PreviewFile::managed` is false for a dropped template's kept file; the plan's history after the apply is where that comes from
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — one escaping function per grammar: reuse the core's, never a copy
  Wiki: also used wiki/pages/cli/porcelain.md, wiki/pages/core/history/plans/dropped-files.md
  Wiki: updated wiki/pages/cli/draft-command/README.md, wiki/pages/cli/apply-command/draft.md, wiki/pages/cli/porcelain.md, wiki/pages/cli/output-and-exit-codes.md
  Wiki: saved ~10 min (wiki/pages/cli/apply-command/draft.md — it pointed to where the review lines and porcelain are built)
  Proposed: records/build/software-development-and-management/proposed/porcelain-kept-unmanaged.md
- 2026-11-19: review round 1 PASS (non-blocking: "still managed" is worked out in three places — widen proposal porcelain-kept-unmanaged to a core query on UpdatePlan; an output-and-exit-codes.md bullet order makes "only escaping function" contradictory; paths.rs doc comment; apply.rs at exactly 200 lines). Merged 20bded93; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/cli/draft-command/README.md — the "Words" section said line text used `escaped` only because `escaped_keeping_lines` was pub(crate); I checked that the change switches `draft show <file>` to the content grammar and updates the section
  Wiki: must-read wiki/pages/cli/apply-command/draft.md — the draft review builds lines with the apply review's `file_lines`, so the note had to come from a `ReviewedFile` wrapper; I checked `DraftedFile` delegates every method except `note`
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — a managed file no template writes any more is marked `Existing` throughout, which matches the e2e expectation "(already in the file); kept as it is; no longer managed"
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — one escaping function per grammar, the core's, never a copy; I checked the wrapper delegates to `paths::escaped_keeping_lines` and `diff` uses the same function
  Wiki: also used wiki/pages/cli/porcelain.md (new kinds only, existing fields kept), .claude/rules/clean-code.md (rules 11, 17, exceptions)
  Wiki: missing — no page says which CLI modules can see each other (`commands::status` is private and `porcelain.rs` re-exports through an explicit list), which is what forced the predicate copy; noted for the librarian in agents/reviewer/cli-commands-porcelain-visibility.md
  Wiki: saved ~5 min (wiki/pages/core/history/ctxm-folder/draft-preview.md — it points to where `managed` is computed)
