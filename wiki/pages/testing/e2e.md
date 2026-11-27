---
covers: [tests/**]
reviewed: 2026-11-27
---
# End-to-end tests

The tests of `tests/e2e/`: the Rust ones run in `scripts/test.sh` (`tiers.md`), the scripted journeys at milestones.

## Approach
Each test builds a temporary project, runs the real `ctxm`
binary or server against it, and checks files on disk.

## Shared support
- Fixtures and builders live in the `ctxm-e2e` library (`tests/e2e/src/`), used as `ctxm_e2e::<module>`; a test
  file never copies one, nor loads one with `#[path]` (`tiers.md`).
- The CLI sandbox: `cli_sandbox` builds `ctxm` once (`binary()`) and runs it in a throwaway home with an empty
  environment (`Sandbox`); `apply_sandbox::ApplySandbox` adds a temporary library and a project folder and runs
  `ctxm -C <project>` with piped stdin (TSK-037). Every `cli*.rs` test file imports them.
- A project with a ctxm history: `managed_project::write_managed_project(project, paths, content)` writes what an
  apply of template `rust` (commit `c0ffee1`, `replace`, no base) leaves: the files, `.ctxm/rendered/` copies and
  the lock, made by the core's `compose_save`. The status and diff tests use it; a test that needs another history
  extends it there. `write_conflicted_project(project, &ConflictedFiles { paths, conflicted, content })` records some of
  them as conflicted, as an update leaves them; the test writes the markers into the file (`cli_resolve.rs`).
- A project applied through the binary, for `update` and `diff --incoming`: `update_sandbox::applied_rust()`
  (`../cli/update-command/README.md`);
- A project with the user's own files under a template, for `unapply` and `diff --original`:
  `unapply_sandbox::applied_team()` (`../cli/unapply-command/README.md`); `registry(&sandbox)` reads the home's registry,
  `make_plain`, `make_executable`, `is_executable` handle the flag.
- The local server: `server_sandbox::Served` starts `ctxm serve --port 0` and sends raw HTTP;
  `Served::start_porcelain` runs `ctxm --porcelain serve` and returns its `library` and `serving` records too
  (`cli_serve.rs`); `served_machine::ServedMachine` is two registered projects (one conflicted, one with an update
  incoming). The server's own contract tests are in `crates/server/tests/contract/` (`../server/local-server.md`);
  probing by hand: `probes/server-probes.md`.
- Several projects of one home and library, for `update --all`: `update_all_sandbox::Machine::with_projects(names)`
  applies `rust` to `<home>/<name>` each (registering them); `ApplySandbox::answering_in(folder, ..)` runs `ctxm -C
  <folder>` and `apply_sandbox::snapshot_of(folder)` snapshots any folder.
- A project with its own `.claude/settings.json` and `.mcp.json`, for the JSON journey (REQ-005): `json_sandbox::applied()` applies template `tools`; `ok(sandbox, args)` (answers `y`, must exit 0) and `squeezed(text)` are there too. `cli_json_journey.rs` is the apply/update/unapply demo, `cli_json_resolved_journey.rs` the owner's v0.5.0 smoke test, `cli_json_array_replace.rs` pins an array entry replaced on one or both sides.
- Libraries with releases, and a project locked by 0.7 (REQ-010): `release_tags`,
  `released_templates`, `release_writing`, `legacy_sandbox`: `library-probes/release-fixtures.md`.
- A project with a draft or an applied own part, for the draft's values and the unapply of an own part (REQ-011):
  `draft_sandbox::drafted_rules()`, `applied_own_part_reading_a_default()`; `expected_runs::ok(&sandbox, args)` (must
  exit 0) and `refused(&sandbox, args)` (exit 1, project unchanged) serve every test file.
- Streams: `ApplySandbox::answering_with_stdout_not_open` and `_discarded` (descriptor 1
  closed, or the null device read-write), `run_without_library`; a test needing non-UTF-8 arguments or a stdout of
  its own builds the `Command`: `ApplySandbox::command_with_os_arguments(&[&OsStr])` run with `apply_sandbox::answered(command, answers)`
  (`cli_template_release_streams.rs`).

- `cli_journey.rs`: one user's `CLAUDE.md` through apply, edit, update, conflict, resolve, `update --all`
  and unapply, checked against the original files; built from the sandboxes above.

## Release 0.1 scenarios (REQ-001 section 6, outline)
- Apply a template of 3 fragments to a project with an existing `CLAUDE.md`: merged by section, history recorded.
- Local edit plus a template change, then `update`: the edit is kept and the change arrives, or a conflict is reported.
- `update --all` updates every registered project and stops on conflicts.
- `unapply` restores the original files.
- The web UI shows the same status and resolves a conflict that the CLI then sees as resolved.

- **Rule (ADR-004):** a failed apply or update leaves the project as it was; failure paths deserve an e2e case.
