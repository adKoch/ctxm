---
covers: [crates/cli/src/commands/update/all.rs, crates/cli/src/commands/update/all/**, crates/cli/src/commands/update/working_tree.rs, crates/cli/src/commands/update/outcome.rs, crates/cli/src/registry.rs, crates/cli/src/registry/**, tests/e2e/tests/cli_update_all*.rs, tests/e2e/src/update_all_sandbox.rs]
reviewed: 2026-10-12
---
# `ctxm update --all <template>`

Built in TSK-016 (ADR-004 decisions 7-8). User-facing description: `docs/cli.md`. The registry it reads:
`../core/history/registry.md`. The per-project flow is `update-command.md`'s, shared, not copied.

## Flow (`commands/update/all.rs`)
1. Refusals first, nothing written: `--yes` (a plan identifier names one plan); then the library is opened and the
   template must be one of `list_templates()`; then the registry is loaded (an unreadable one is an error).
2. `update_each` visits `registry.projects(template)` in path order. A turn (`all/visit.rs`): heading (`project
   <path>`, porcelain `project`), then `is_dir` (else `missing`), `set_current_dir` into the project, `load_history`
   (`None`: `not-managed`), `applied_named` (another or no template: `not-using`; several: the single update's
   error), the git warning, then `Run::update`, the same call `ctxm update` makes.
3. A turn's error is printed with `Output::report_error` and ends it `failed`. `Ending::stops` (`conflicts`,
   `failed`) ends the run; the rest are `not-done`. The summary (`all/summary.rs`) prints one line per project, or
   `outcome` records, and gives the exit code.

## Decisions
- **Changing the process directory per project** keeps every adapter call as it is: `project()` is
  `ProjectDir::new(".")`, `project_builtins` and `not_managed` read `current_dir`, so each project behaves as `ctxm
  -C <project> update`. Registered paths are absolute, so nothing depends on the previous directory.
  Anything resolved from the current directory (library, registry path) is resolved before the loop; keep it so.
- `Run` (library, arguments, output) and `Session` live in `update.rs`; `Session::run` returns an `Outcome`
  (`update/outcome.rs`: `Finish` + `conflicts_left`). `ctxm update` turns it into its exit code; `--all` into an
  `Ending` (`Ending::after`): whatever would make `ctxm update` exit 2 stops the run, also an up-to-date project
  whose old conflicts are not resolved. A dry run never stops.
- `notices` (the git warning) are printed by `Session` after the review, before the dry-run stop and the question.
  With `--all` the per-project `--yes` hint is not printed (it would be refused); the summary says "Dry run".
- Declining one project goes on to the next; the run then exits 3 (unless 1 or 2 came first).
- **Git status** (`update/working_tree.rs`): `git2` (`Repository::discover`, `statuses`), no git binary (ADR-009).
  Untracked files count (git cannot give them back), file by file (`recurse_untracked_dirs`), except under a `.ctxm`
  component: an uncommitted `.ctxm/` (the project's or a nested one's) would warn on every run. The pathspec limits
  the check to the project's folder and is literal (`disable_pathspec_match`): `a*` must not take in a sibling `ab`.
  A git error is `unknown`, a warning, never a refusal.
- `--var` applies to every project of the run.

## Registry file (`crates/cli/src/registry.rs`)
`RegistryFile::locate` uses `Environment::registry_file` (`$XDG_DATA_HOME` or `~/.local/share`, then
`ctxm/registry.toml`). `save` writes `registry.toml.<pid>.new` with `create_new`, `sync_all`, then renames it over the
file; on failure it removes the staged file and reports the registry unchanged. No lock between two `ctxm`
processes: two applies at the same moment can lose one entry (the later rename wins).
`registry/registration.rs`: `apply` calls `Registration::prepare` after the review, before the question (an
unreadable registry refuses the apply, nothing written), and `record` after the write. A failure there is exit 1 and
says the template was applied but the project not registered, after the written summary (`apply-command.md`). No
home directory: `NoDataHome` (`library-and-config.md`). A project path that is not UTF-8 is not registered (a
note on stderr): the registry is TOML text.

## Tests
Unit: `all/summary/tests.rs`, `outcome/tests.rs`, `working_tree/tests.rs` (a temporary git repository),
`../../core` `registry/tests.rs`. E2e: `cli_update_all.rs` (registering, two projects, declined, dry run,
porcelain), `cli_update_all_stops.rs` (conflict stop, flags, git warning, untracked files), `cli_update_all_refusals.rs`, and
`cli_apply_registry.rs` (registry save failure, no home directory); the update ones share
`ctxm_e2e::update_all_sandbox::Machine` (`../testing/e2e.md`).
