---
id: TSK-027
title: CLI foundation — library location and init, templates and show, output style and exit codes
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-027-cli-foundation
depends_on: [TSK-012, TSK-022]
scope: [Cargo.toml (dependency lines), Cargo.lock, crates/cli/**, tests/e2e/tests/cli*.rs (new CLI tests only), docs/**, wiki/pages/cli/**, wiki/pages/development/scripts.md, crates/library-git/** (library creation moves into the adapter)]
wiki:
  - wiki/pages/core/library/storage-and-pins.md   # the git library the CLI opens; layout and pins
  - wiki/pages/core/library/joining.md   # the flattened preview that `show` prints
  - wiki/pages/core/library/templates.md   # targets, merge types, sources shown by `show`
  - wiki/pages/architecture/ports-and-adapters.md   # LibraryStore and GitLibrary the CLI wires to the core
  - wiki/pages/architecture/workspace.md   # CLI crate dependencies; no logic in the CLI (ADR-002); dependency rule ADR-012
  - wiki/pages/testing/e2e.md   # e2e tests run the real binary on throwaway libraries
  - wiki/pages/development/scripts.md   # keeping `--help` and docs/ in agreement; which script to run
  - wiki/pages/testing/git-adapter-probes.md   # building throwaway libraries with git2
rounds: { review: 3/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-014)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/README.md   # the commands and rules of ADR-014; no closer model exists (first command)
- wiki/pages/cli/library-and-config.md   # resolution order, `library init`, config file
- wiki/pages/cli/output-and-exit-codes.md   # colours, `--porcelain`, escaping, exit codes 0-3
- wiki/pages/core/library/flattening.md   # what `show` prints: ordered entries with targets, merge types, sources

## Goal
The `ctxm` binary finds (or creates) the user's library, lists and previews templates, and has the output conventions
every later command uses — colours only on a terminal, `--porcelain` for scripts, escaped template text, fixed exit
codes (ADR-014).

## Acceptance criteria
```gherkin
Scenario: the library location is resolved in a fixed order
  Given no configuration, then `ctxm config library <path>` run, then also CTXM_LIBRARY set
  When `ctxm templates` runs in each case
  Then it uses ~/.local/share/ctxm/library, then the configured path, then the CTXM_LIBRARY path (environment >
    config > default, ADR-014), and says which

Scenario: a library is initialised
  Given no library at the chosen location
  When `ctxm library init` runs
  Then a git repository with `local/templates/` and `local/fragments/` and one commit exists there, and running it
    again refuses without changing anything

Scenario: templates are listed and previewed
  Given a library with templates "claude-base", "rust" and "game"
  When `ctxm templates` and `ctxm show game` run
  Then the names are listed sorted, and `show` prints the flattened entries in order with targets, merge types and
    sources, every template-supplied name escaped

Scenario: output suits terminals and scripts
  When any command runs with output to a pipe, with NO_COLOR set, or with --porcelain
  Then no colour codes are printed, and --porcelain prints stable, documented, line-based output

Scenario: exit codes are fixed
  When a command succeeds, fails, leaves conflicts, or is aborted by the user
  Then it exits with 0, 1, 2 or 3 respectively (documented in --help and docs/)
```

## Constraints
- The CLI wires adapters to the core (it may depend on `ctxm-core`, `ctxm-library-git`); no merge or library logic
  in the CLI crate (ADR-002).
- `-C <dir>` sets the project directory for all commands (used from TSK-014 on).
- e2e tests run the real binary against throwaway libraries built with `git2`, with HOME and XDG dirs pointed at temp
  folders (never the owner's real ones).
- Dependencies per ADR-012 (e.g. a small terminal-colour crate, if any).

## Out of scope
- apply/status/diff/update/resolve/unapply/registry (TSK-014..016).

## Testing notes
Check `--help` and `docs/` agree; run with `NO_COLOR=1` and through a pipe.

## Release notes
`ctxm` finds or creates your library, lists templates and previews what a template would apply.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 3; ADR-014). Wave 1, parallel with TSK-025, TSK-026,
  TSK-013.
- 2026-10-11: Leader: library precedence clarified in ADR-014 (environment > config > default); `wiki/pages/cli/library-and-config.md` states the opposite order and must be corrected in this task.
- 2026-10-11: librarian batch 1dc7dbd set `wiki:` and Must read. Dispatched to worker (worktree), wave 1 in parallel.
- 2026-10-11: submission 7ec1bac on task/TSK-027-cli-foundation. Worker's lines:
  Wiki: must-read wiki/pages/cli/README.md — the commands list and rules of ADR-014 (-C, templates/show/library init/config); there is no closer model yet
  Wiki: must-read wiki/pages/cli/library-and-config.md — the order was stated wrongly (config > env); corrected to environment > config > default; library init makes `local/templates` and `local/fragments` plus one commit and refuses on an existing library
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — colours only on a terminal with NO_COLOR respected, `--porcelain` is stable line output, template text is escaped, exit codes 0-3 appear in --help and docs
  Wiki: must-read wiki/pages/core/library/flattening.md — `flatten` returns ordered entries (fragment, target, merge_type, render, source) plus merged variables, and `Flattened::preview` prints them already escaped
  Wiki: read wiki/pages/core/library/storage-and-pins.md, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/architecture/workspace.md, wiki/pages/development/scripts.md, wiki/pages/development/working-in-worktrees.md, wiki/pages/testing/git-adapter-probes.md (not reopened for tests; the e2e helpers `library_repo.rs` and `claude_library.rs` serve), wiki/pages/core/library/template-toml.md
  Wiki: updated wiki/pages/cli/README.md, wiki/pages/cli/library-and-config.md, wiki/pages/cli/output-and-exit-codes.md, wiki/pages/development/scripts.md
  Wiki: saved ~10 min (wiki/pages/core/library/flattening.md and the library-git doc comments told me the adapter API directly) | cost ~5 min (finding that `escaped` is `pub(crate)` in core, and which e2e helpers could be reused)
  Dependency: none new to the lock (CLI names existing workspace crates git2, toml_edit, ctxm-library-git; no colour crate).
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (2 blocking: a broken pipe or full disk makes the binary panic with exit 101; `--porcelain config library` prints a bare path, not a record. Non-blocking: relative CTXM_LIBRARY resolved after -C; empty/relative config values; init's error on permission denied and half-made repos; porcelain escaping not specified exactly; escaping copied from the core → proposed; library init repeats the adapter's layout → proposed). Probes otherwise held (precedence, config preservation, init cases, hostile names, colours, exit codes). Reviewer's lines:
  Dependency: git2 (new to the CLI crate, already in the workspace) — accepted; should move into the adapter (item 9).
  Dependency: toml_edit (new to the CLI crate, already in the workspace) — accepted.
  Dependency: no colour crate — accepted.
  Wiki: must-read wiki/pages/cli/README.md — the CLI only wires adapters, with no library logic (items 8 and 9 come from this rule); commands built so far are templates/show/library init/config plus -C and --porcelain
  Wiki: must-read wiki/pages/cli/library-and-config.md — the order is now environment > config > default, matching ADR-014 Clarifications; the rule-line change is the one the Leader's log entry required
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — exit codes 0-3 are fixed (the basis of item 1); colour only on a terminal with NO_COLOR respected (probed with `script`)
  Wiki: must-read wiki/pages/core/library/flattening.md — `Flattened::preview` is already escaped and the CLI prints it as is; I checked that escaping against the porcelain records (item 8)
  Wiki: read .claude/rules/clean-code.md, .claude/rules/verification.md, wiki/pages/development/working-in-worktrees.md, wiki/pages/testing/probing-refusals.md, ADR-014 with Clarifications, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/architecture/workspace.md
  Wiki: missing — how a command must handle a broken pipe or failed stdout write (no page says it; I added a note for the librarian)
  Wiki: saved ~5 min (probing-refusals.md: I checked that each refusal names the construct, one construct per case) | cost ~10 min (building hostile-name libraries: the adapter silently drops bad template names, which no CLI page mentions)
  Proposed: records/build/software-development-and-management/proposed/export-core-escaping.md
  Proposed: records/build/software-development-and-management/proposed/library-init-in-git-adapter.md
- 2026-10-11: Leader decisions: (3) make a relative CTXM_LIBRARY absolute before -C, and show the resolved path; (4) an empty config value counts as unset; a relative path in config.toml is refused with a clear message; (5) report the I/O error itself; (6) init cleans up what its own run created on failure; (7) list the exact escape sequences; (9) done here — library creation moves into `ctxm-library-git` (scope widened), the CLI calls it; the proposed item is retired; (8) stays proposed (core is being changed by TSK-013) — after TSK-013 merges. Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission 7f22506 (merge of main 17e440a; f4d12f6 fixes: quiet broken pipe exit 1, porcelain config record, absolute library paths, empty/relative config values, real I/O errors, init rollback, exact escapes; `GitLibrary::create` in the adapter, git2 left the CLI). Worker's lines:
  Wiki: must-read wiki/pages/cli/README.md — the command list and the rule that the CLI only wires adapters to the core (so library creation belongs in the adapter, not in the CLI)
  Wiki: must-read wiki/pages/cli/library-and-config.md — resolution order environment > config > default, and `library init` makes the `local/` layout with one commit and refuses an existing library
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — exit codes 0-3 are fixed, so a panic with exit 101 on a closed stdout breaks the contract
  Wiki: must-read wiki/pages/core/library/flattening.md — `Flattened::preview` is already escaped and is printed as is by `show`
  Wiki: read wiki/pages/core/library/storage-and-pins.md, wiki/pages/development/working-in-worktrees.md
  Wiki: updated wiki/pages/cli/library-and-config.md, wiki/pages/cli/output-and-exit-codes.md, wiki/pages/core/library/storage-and-pins.md (one line)
  Wiki: saved ~5 min (wiki/pages/core/library/storage-and-pins.md: where the adapter layout constants live) | cost ~3 min (finding the adapter's committer fallback in write.rs before moving it)
  Dependency: none new (git2 removed from crates/cli).
- 2026-10-11: Leader: a closed pipe ends quietly with exit 1 (not 0: the output was cut short). Dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: CHANGES REQUESTED (1 blocking: init's rollback deletes the user's dangling symlink — `exists()` follows links. Non-blocking: escape-table wording; `--help` to a full device exits 0; a misleading message when a parent path is a file; storage-and-pins.md one-line pointer accepted). All round-1 fixes confirmed on the real binary. Reviewer's lines:
  Wiki: must-read wiki/pages/cli/README.md — the CLI only wires adapters (checked: library creation now lives in `ctxm-library-git` and the CLI only calls `GitLibrary::create`)
  Wiki: must-read wiki/pages/cli/library-and-config.md — environment > config > default; the new lines (absolute CTXM_LIBRARY before -C, empty means unset, relative refused, rollback) match what I probed except the symlink case
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — exit codes 0-3 are fixed; the closed pipe and /dev/full now exit 1 instead of 101
  Wiki: must-read wiki/pages/core/library/flattening.md — `Flattened::preview` is already escaped; the docs claim that the preview leaves `'` as `'` matches the core's `{:?}`
  Wiki: read wiki/pages/development/working-in-worktrees.md (the merge-tree replay of a merge), wiki/pages/core/library/storage-and-pins.md, records/design/architecture-management/ADR-014-cli-design.md
  Wiki: saved ~5 min (working-in-worktrees.md: replaying the merge read-only with merge-tree) | cost ~5 min (whether `remove_dir_all` follows a symlink; no page covers symlink-safe rollback)
- 2026-10-11: Leader decisions: (1) a symlink (dangling or not) at the location or on its path is never removed — "existed before" uses lstat, and a dangling symlink at the location is refused as Occupied; (2)–(4) do them; (5) accepted. Findings sent to the worker, review round 2/3 (next review is the last).
- 2026-10-11: resubmission 76b0199 (blocking fixed: lstat for "existed before", dangling symlink refused as Occupied, undo never removes a symlink; 2–4 done). Worker's lines:
  Wiki: must-read wiki/pages/cli/README.md — the CLI only wires adapters to the core, so the rollback fix stays in the adapter (`crates/library-git`)
  Wiki: must-read wiki/pages/cli/library-and-config.md — `library init` refuses a location that is not an empty folder, before changing anything
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — exit codes are fixed at 0-3, so a failed write of `--help` must be 1, not 0
  Wiki: must-read wiki/pages/core/library/flattening.md — nothing from it was needed this round (`show` is unchanged)
  Wiki: updated wiki/pages/cli/library-and-config.md
  Wiki: saved ~3 min (wiki/pages/cli/library-and-config.md: the earlier rollback design) | cost ~0 min
  Dependency: none
- 2026-10-11: dispatched to reviewer, review round 3 (last).
- 2026-10-11: review round 3: PASS (symlinks never removed by the rollback, probed at the location, as parents and as targets; files in the way named; `--help`/`--version` to a full device exit 1; escape description matches real output. Nit: the message for a dangling-symlink parent does not name the symlink). Reviewer's lines:
  Wiki: must-read wiki/pages/cli/README.md — the CLI only wires adapters; the rollback fix stays in `crates/library-git`
  Wiki: must-read wiki/pages/cli/library-and-config.md — `library init` refuses a location that is not an empty folder and removes only what it created; the new lstat line matches what I probed
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — exit codes are fixed at 0-3; a failed `--help` write now gives 1
  Wiki: must-read wiki/pages/core/library/flattening.md — not needed this round (`show` and its escaping are unchanged)
  Wiki: read agents/reviewer/cli-binary-probes.md (my own probe list, reused for this round)
  Wiki: saved ~5 min (cli-binary-probes.md: the symlink and /dev/full probes were ready to rerun) | cost ~0 min
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
