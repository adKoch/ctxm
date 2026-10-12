---
id: TSK-043
title: Small corrections — update --all warning, literal pathspec, apply reports after a registry failure, no-home message
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-043-small-corrections-6
depends_on: [TSK-016]
scope: [crates/cli/src/commands/update/working_tree.rs, crates/cli/src/commands/update/working_tree/tests.rs, crates/cli/src/commands/apply.rs, crates/cli/src/error.rs, crates/cli/src/environment.rs, tests/e2e/src/** (fixtures only), tests/e2e/tests/cli_update_all*.rs, tests/e2e/tests/cli_apply*.rs, docs/cli.md, wiki/pages/cli/**]
wiki:
  - wiki/pages/cli/output-and-exit-codes.md   # error printing, exit code 1, stdout and stderr order
  - wiki/pages/cli/porcelain.md   # the applied record printed before the registry error
  - wiki/pages/core/history/registry.md   # registry model and where it lives
  - wiki/pages/testing/e2e.md   # update_all_sandbox, apply_sandbox, env_clear
  - wiki/pages/testing/probes/update-probes.md   # hand-made git library for probing update
  - wiki/pages/testing/probing-refusals.md   # one construct per case for the mutation probes
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-016 reviewer, TSK-016 worker]
approved_by: adam koc (standing approval for corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/update-all-command.md   # closest model: git warning, per-project flow, registry save; the page TSK-043 corrects
- wiki/pages/cli/apply-command.md   # apply flow, registry step after the write, what is printed when

[worker]
- wiki/pages/cli/library-and-config.md   # Environment, XDG_DATA_HOME, HOME and the no-home error

[reviewer, tester]
- wiki/pages/testing/probes/cli-binary-probes.md   # running the binary with an empty environment, probing one construct per case

## Goal
Four corrections from the TSK-016 review: the `update --all` warning also counts edits git could not undo (untracked
files outside `.ctxm/`, ADR-004 decision 8); the project folder is matched literally in the git check; an apply whose
registry save fails still reports what it wrote; and the no-home error names what the failing command needs.

## Acceptance criteria
```gherkin
Scenario: untracked edits are warned about
  Given a registered project in a git working tree with an untracked file outside `.ctxm/`, and another whose only
    untracked files are inside `.ctxm/`
  When `ctxm update --all <template>` runs
  Then the first is warned about as uncommitted before its question, and the second is not

Scenario: a project folder with glob characters
  Given a project folder named with `*`, `?` or `[` inside a larger git repository, next to a sibling folder the glob
    would match
  When the uncommitted check runs
  Then only the project's own folder is checked

Scenario: a registry save that fails after the write
  Given an apply whose files and history are written, and a registry that cannot be saved
  When the apply finishes
  Then the written summary (and the `applied` porcelain record) is printed before the error, and the exit code is 1

Scenario: apply without a home directory
  Given no HOME, CTXM_LIBRARY and XDG_CONFIG_HOME set, and no XDG_DATA_HOME
  When `ctxm apply <template>` runs
  Then the error names XDG_DATA_HOME (or HOME) as what to set, nothing is written, and other commands keep a message
    that is right for them
```

## Constraints
- Correction: no other behaviour change; existing tests pass unchanged in what they assert (a test that pins the
  old untracked rule is corrected, and the Submission says which).

## Out of scope
- Where the registry lives; locking between processes.

## Testing notes
Mutation probes for the untracked rule, the literal pathspec and the print order (one construct per case); run the
binary with `env -i CTXM_LIBRARY=... XDG_CONFIG_HOME=...`.

## Release notes
`update --all` also warns about untracked edits; clearer message when no home directory is set.

## Log
- 2026-10-12: created by the Leader from proposed `update-all-review-followups` (TSK-016 reviewer, with the Leader's
  decisions) and `no-home-message-registry` (TSK-016 worker). Milestone 3, wave 8, in parallel with TSK-042.
- 2026-10-12: librarian batch 04ad403 set `wiki:` and Must read. Dispatched to worker (worktree), wave 8.
- 2026-10-12: submission 9a60d48 on task/TSK-043-small-corrections-6 (untracked paths with a `.ctxm` component are
  left out, nested projects included; new `CliError::NoDataHome`; test `an_untracked_file_does_not_count` replaced).
  Worker's lines:
  Wiki: must-read wiki/pages/cli/update-all-command.md — git status uses git2 `statuses` with a pathspec limited to the project folder; untracked files were left out (the two lines I rewrote)
  Wiki: must-read wiki/pages/cli/apply-command.md — step 8: the registry is read before the question and saved after the write, which is why the summary can be printed before the save error
  Wiki: must-read wiki/pages/cli/library-and-config.md — HOME/XDG are read once into `Environment`, and empty counts as unset; the registry needs HOME or an absolute XDG_DATA_HOME
  Wiki: also used wiki/pages/testing/e2e.md (apply_sandbox / update_all_sandbox env_clear runs)
  Wiki: updated wiki/pages/cli/update-all-command.md (untracked rule, literal pathspec, error order, tests), wiki/pages/cli/apply-command.md (step 8 print order, cli_apply_registry tests), wiki/pages/cli/library-and-config.md (NoDataHome vs NoHomeDirectory)
  Wiki: saved ~10 min (update-all-command.md: it pointed straight to working_tree.rs and the registration flow)
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: PASS (non-blocking: the glob test does not assert the folder's own edit still counts —
  probed correct by the reviewer; two long wiki lines). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/update-all-command.md — git status is git2 `statuses` with a pathspec limited to the project folder, and a git error is `unknown` (a warning, never a refusal); I checked the new untracked/literal rules against it
  Wiki: must-read wiki/pages/cli/apply-command.md — step 8: `Registration` is read before the question and saved after the write, so a missing home refuses before anything is written and a failed save can come after the summary
  Wiki: must-read wiki/pages/testing/probes/cli-binary-probes.md — isolate every run and probe one construct per case; I probed the glob pathspec one name per case (`a*`, `a?`, `[ab]`, prefix sibling `abc`) in a scratch copy
  Wiki: read wiki/guidelines.md (not opened; line-width check done by comparison), .claude/rules/clean-code.md
  Wiki: missing — how libgit2 treats a literal (disable_pathspec_match) folder pathspec; written to agents/reviewer/git2-literal-pathspec.md
  Wiki: cost ~5 min (whether disable_pathspec_match still matches files under a folder named with glob characters)
