---
id: TSK-027
title: CLI foundation — library location and init, templates and show, output style and exit codes
status: working
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-027-cli-foundation
depends_on: [TSK-012, TSK-022]
scope: [Cargo.toml (dependency lines), Cargo.lock, crates/cli/**, tests/e2e/tests/cli*.rs (new CLI tests only), docs/**, wiki/pages/cli/**, wiki/pages/development/scripts.md]
wiki:
  - wiki/pages/core/library/storage-and-pins.md   # the git library the CLI opens; layout and pins
  - wiki/pages/core/library/joining.md   # the flattened preview that `show` prints
  - wiki/pages/core/library/templates.md   # targets, merge types, sources shown by `show`
  - wiki/pages/architecture/ports-and-adapters.md   # LibraryStore and GitLibrary the CLI wires to the core
  - wiki/pages/architecture/workspace.md   # CLI crate dependencies; no logic in the CLI (ADR-002); dependency rule ADR-012
  - wiki/pages/testing/e2e.md   # e2e tests run the real binary on throwaway libraries
  - wiki/pages/development/scripts.md   # keeping `--help` and docs/ in agreement; which script to run
  - wiki/pages/testing/git-adapter-probes.md   # building throwaway libraries with git2
rounds: { review: 0/3, defect: 0/3 }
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
