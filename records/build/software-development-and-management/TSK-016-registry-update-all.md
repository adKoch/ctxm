---
id: TSK-016
title: "Registry of projects, and `ctxm update --all <template>`"
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-016-registry-update-all
depends_on: [TSK-031, TSK-035]
scope: [crates/core/src/registry/** (new), crates/core/src/lib.rs (one line `pub mod registry;`), crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `update` lines only), crates/cli/src/commands/apply.rs (registering only), crates/cli/src/commands/update.rs, crates/cli/src/commands/update/**, crates/cli/src/environment.rs and crates/cli/src/location.rs (where the registry lives), crates/cli/src/registry.rs and crates/cli/src/registry/** (new, if the file adapter lives in the CLI), crates/cli/src/porcelain.rs and crates/cli/src/porcelain/** (new records; the module may be split, see proposed porcelain-module-size), crates/cli/Cargo.toml (dependency lines), Cargo.toml, Cargo.lock, tests/e2e/src/** (new fixtures), tests/e2e/tests/cli_update_all*.rs, docs/cli.md, wiki/pages/cli/**, wiki/pages/core/history/registry.md]
wiki:
  - wiki/pages/cli/apply-command.md   # the apply that registers a project; review and question steps
  - wiki/pages/testing/e2e.md   # ctxm_e2e fixtures: add the registry and several projects there
  - wiki/pages/testing/probes/update-probes.md   # a hand-made git library for probing update
  - wiki/pages/core/history/ctxm-folder.md   # "not managed by ctxm" (no lock) for the flagged projects
  - wiki/pages/core/history/status-and-diff.md   # conflicted files an update leaves
  - wiki/pages/core/history/resolve.md   # why exit code 2 persists after a conflict
  - wiki/pages/testing/probing-refusals.md   # probing each refusal on its own
  - wiki/pages/development/working-in-worktrees.md   # running the binary from a task worktree
  - wiki/pages/core/history/write-refusals.md   # all-or-nothing writes, for the registry file
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-035 worker (porcelain-module-size), TSK-035 reviewer]
approved_by: adam koc (release plan 0.1; ADR-004 decisions 7-8, ADR-014)
---
## Must read
`[worker, reviewer, tester]`
- wiki/pages/cli/update-command.md   # closest model: the per-project flow `--all` repeats, shared not copied
- wiki/pages/core/history/registry.md   # the registry rule (flag missing projects); this task builds it
- wiki/pages/cli/output-and-exit-codes.md   # porcelain records, escaping, exit codes; the porcelain size correction

`[worker]`
- wiki/pages/cli/library-and-config.md   # where the user's ctxm data and the library live, `-C`

`[reviewer, tester]`
- wiki/pages/testing/probes/cli-binary-probes.md   # running the binary with a temporary home; stdin per question

## Goal
ctxm remembers which projects on this machine use which template, so `ctxm update --all <template>` brings a template's
change to every one of them, with the same review per project, stopping at the first conflict and flagging projects
that are missing or have uncommitted changes (REQ-001 §4.7, §6; ADR-004).

## Acceptance criteria
```gherkin
Scenario: an apply registers the project
  Given a template applied to two projects
  When the registry is read
  Then it lists both projects' absolute paths under the template, once each, and nothing else changed in the library

Scenario: update --all reaches every registered project
  Given a newer library commit and two registered projects
  When `ctxm update --all <template>` runs and the user answers y for each
  Then each project gets the update with the same per-project review and question as `ctxm update`, and a summary
    lists each project's outcome; `--dry-run` shows every project's review and writes nothing

Scenario: update --all stops at a conflict
  Given three registered projects where the second ends with a conflict
  When `ctxm update --all <template>` runs
  Then the first is updated, the second is written with its conflict, the third is not touched and is listed as not
    done, and the exit code is 2

Scenario: missing and uncommitted projects are flagged
  Given a registered project folder that no longer exists, one no longer managed by ctxm, and one in a git working
    tree with uncommitted changes
  When `ctxm update --all <template>` runs
  Then the missing and unmanaged ones are flagged and skipped (not an error), and the uncommitted one is warned about
    in its review before the question

Scenario: refusals
  Given an unknown template, or `--all` together with `--yes`
  When `ctxm update --all` runs
  Then a named error says why and nothing is written
```

## Constraints
- The registry holds only project paths per template, no history (ADR-004 decision 7). It is per machine: it is kept
  with the user's ctxm data, outside the library's git history, so it is never shared or synced; the Submission says
  where and why.
- Writes to the registry are all or nothing; a registry that cannot be read is a named error, never guessed.
- The per-project flow is `ctxm update`'s (TSK-035), shared, not copied; output, `--porcelain`, `-C`, exit codes
  and escaping as built.
- Unapply removes a project from the registry later (TSK-036).
- Dependencies per ADR-012 (reading a project's git status may need one; the reviewer decides).
- Folded-in corrections from the TSK-035 review: porcelain.rs is back under the 200-line limit; an up-to-date update
  in porcelain names the files still conflicted, as the human output does; "1 file with conflicts …: a.md. Edit
  them" reads right for one file.
- Shared with TSK-040: the history struct literals in tests/e2e/src/managed_project.rs and in crates/cli tests (one
  added field); the second to merge brings main in.

## Out of scope
- `unapply` (TSK-036); several templates per project.

## Testing notes
Run the binary with a temporary home, library and several temporary projects (one a git working tree with an
uncommitted change, one deleted); answer through stdin per project; check nothing is written on refused paths.

## Release notes
`ctxm update --all <template>` updates every project that uses a template.

## Log
- 2026-10-12: written in full by the Leader. Milestone 3, wave 7 (after the re-cut; was wave 8).
- 2026-10-12: librarian batch 8800f28 set `wiki:` and Must read. Dispatched to worker (worktree), wave 7.
- 2026-10-12: submission 1da0205 on task/TSK-016-registry-update-all (registry at `$XDG_DATA_HOME/ctxm/registry.toml`,
  default `~/.local/share/ctxm/registry.toml`; `update --all` runs each project as `-C <p> update`; git2 in the CLI for
  the uncommitted warning). Leader: `mod registry;` in crates/cli/src/main.rs and the description edits in
  testing/e2e.md and testing/probes/update-probes.md (outside the listed scope) are accepted. Worker's lines:
  Wiki: must-read wiki/pages/cli/update-command.md — the apply's steps run through a `Session` (planner, arguments, output); I extended it with `Run`/`Outcome` so `--all` calls the same flow, not a copy
  Wiki: must-read wiki/pages/core/history/registry.md — rule (ADR-004): a missing project is flagged, not an error; `missing` is a summary word and does not change the exit code
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — a field that classifies holds a fixed word from a `match`, never a Display sentence (outcome and working-tree words follow this); the page was at 600 words, so the porcelain part moved to the new cli/porcelain.md
  Wiki: must-read wiki/pages/cli/library-and-config.md — `XDG_DATA_HOME` replaces `~/.local/share` when absolute and empty variables count as unset; the registry path reuses `base_directory`
  Wiki: also used wiki/pages/cli/apply-command.md, wiki/pages/testing/e2e.md, wiki/pages/core/history/write-refusals.md, wiki/pages/testing/probes/update-probes.md, wiki/guidelines.md, wiki/pages/development/working-in-worktrees.md
  Wiki: created wiki/pages/cli/update-all-command.md, wiki/pages/cli/porcelain.md
  Wiki: updated wiki/pages/core/history/registry.md, wiki/pages/cli/README.md, wiki/pages/cli/update-command.md, wiki/pages/cli/output-and-exit-codes.md (559 words), wiki/pages/cli/apply-command.md, wiki/pages/cli/library-and-config.md, wiki/pages/testing/e2e.md, wiki/pages/testing/probes/update-probes.md
  Wiki: saved ~10 min (wiki/pages/cli/update-command.md)
  Wiki: cost ~3 min (the worktree shell refuses heredocs, python and chained `cd && …` lines with git or nix; working-in-worktrees.md already says so)
  Dependency: git2 (in ctxm-cli) — reads whether a project has uncommitted changes, for the `update --all` warning — alternatives: the git binary (rejected: ADR-009, no git at run time), a new function in ctxm-library-git (outside scope) — adds no new crate (already in the workspace with vendored libgit2, ADR-009/ADR-012 decision 5); Cargo.lock changes by one line; no build-time impact
  Proposed: records/build/software-development-and-management/proposed/no-home-message-registry.md
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: PASS (non-blocking: untracked files do not count as uncommitted; the git pathspec is a
  glob; a failed registry save skips the `applied` record; a bool parameter in `Summary::new`; apply now needs a home
  for the registry). Reviewer's lines:
  Dependency: git2 (ctxm-cli) — accepted — needed to read a project's git status for the ADR-004 decision 8 warning. The git binary is ruled out (ADR-009), and the other option, a new function in ctxm-library-git, is outside the scope. git2 is already in the workspace with vendored libgit2, so no new crate comes in: Cargo.lock changes only by the ctxm-cli dependency line, and there is no new transitive tree, license or build cost.
  Wiki: must-read wiki/pages/cli/update-command.md — the per-project flow must be shared, not copied; checked: `Run`/`Session::run` → `Outcome` is the single path for both `update` and `--all`
  Wiki: must-read wiki/pages/core/history/registry.md — a missing project is flagged, not an error; checked: `Ending::Missing` does not change the exit code (summary.rs `exit_status`)
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — classifying porcelain fields hold fixed words from a `match`; checked `Ending::word` and the `working-tree` records
  Wiki: must-read wiki/pages/testing/probes/cli-binary-probes.md — isolate every run with a temporary HOME/XDG; checked the e2e sandboxes `env_clear` and set HOME, so the registry stays in the temp home
  Wiki: also used .claude/rules/clean-code.md, records/design/architecture-management/ADR-004 (decisions 7-8), wiki/pages/core/history/write-refusals.md
  Wiki: saved ~5 min (wiki/pages/cli/update-command.md)
  Wiki: missing — nothing on whether untracked files count as "uncommitted changes" for the ADR-004 warning (note left in agents/reviewer/update-all-registry-review.md)
- 2026-10-12: Leader decisions on the non-blocking items: untracked files outside `.ctxm/` count as uncommitted
  (ADR-004 decision 8 guards edits git cannot undo), the pathspec is literal, and a failed registry save still prints
  what was written — proposed `update-all-review-followups`; apply needing a home for the registry is kept (safe:
  nothing is written).
