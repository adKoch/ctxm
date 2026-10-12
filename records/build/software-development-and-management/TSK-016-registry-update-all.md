---
id: TSK-016
title: "Registry of projects, and `ctxm update --all <template>`"
status: submitted
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-016-registry-update-all
depends_on: [TSK-031, TSK-035]
scope: [crates/core/src/registry/** (new), crates/core/src/lib.rs (one line `pub mod registry;`), crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `update` lines only), crates/cli/src/commands/apply.rs (registering only), crates/cli/src/commands/update.rs, crates/cli/src/commands/update/**, crates/cli/src/environment.rs and crates/cli/src/location.rs (where the registry lives), crates/cli/src/registry.rs and crates/cli/src/registry/** (new, if the file adapter lives in the CLI), crates/cli/src/porcelain.rs and crates/cli/src/porcelain/** (new records; the module may be split, see proposed porcelain-module-size), crates/cli/Cargo.toml (dependency lines), Cargo.toml, Cargo.lock, tests/e2e/src/** (new fixtures), tests/e2e/tests/cli_update_all*.rs, docs/cli.md, wiki/pages/cli/**, wiki/pages/core/history/registry.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-035 worker (porcelain-module-size), TSK-035 reviewer]
approved_by: adam koc (release plan 0.1; ADR-004 decisions 7-8, ADR-014)
---
## Must read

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
