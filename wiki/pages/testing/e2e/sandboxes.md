---
covers: [tests/e2e/src/expected_runs.rs, tests/e2e/src/update_pins_sandbox.rs, tests/e2e/src/library_repo.rs, tests/e2e/src/cli_sandbox.rs, tests/e2e/src/apply_sandbox.rs, tests/e2e/src/apply_sandbox/**, tests/e2e/src/managed_project.rs, tests/e2e/src/update_sandbox.rs, tests/e2e/src/unapply_sandbox.rs, tests/e2e/src/update_all_sandbox.rs, tests/e2e/src/json_sandbox.rs, tests/e2e/src/unreleased_at_head.rs]
reviewed: 2026-11-30
---
# CLI sandboxes

The sandboxes the `cli*.rs` tests run the built `ctxm` in: a throwaway home, a library, a project.

- The CLI sandbox: `cli_sandbox` builds `ctxm` once (`binary()`) and runs it in a throwaway home with an empty
  environment (`Sandbox`); `apply_sandbox::ApplySandbox` adds a temporary library and a project folder and runs
  `ctxm -C <project>` with piped stdin (TSK-037). Every `cli*.rs` test file imports them.
- A project with a ctxm history: `managed_project::write_managed_project(project, paths, content)` writes what an
  apply of template `rust` (commit `c0ffee1`, `replace`, no base) leaves: the files, `.ctxm/rendered/` copies and
  the lock, made by the core's `compose_save`. The status and diff tests use it; a test that needs another history
  extends it there. `write_conflicted_project(project, &ConflictedFiles { paths, conflicted, content })` records some of
  them as conflicted, as an update leaves them; the test writes the markers into the file (`cli_resolve.rs`).
- A project applied through the binary, for `update` and `diff --incoming`: `update_sandbox::applied_rust()`
  (`../../cli/update-command/README.md`);
- Fixture templates committed and never released (most tests): the sandbox runs `apply <template>` and
  `draft add <template>` of such a template with `--commit` at the library's head (`unreleased_at_head`), as REQ-010 D7
  asks of a user; `ApplySandbox::exact()` runs as written, for the refusal tests.
  `ApplySandbox::signing_at_a_fixed_second` signs the library's commits at one fixed second, for ids that are the same
  on every run (`fixtures-with-releases.md`). `draft_sandbox::follow_the_library` takes a template's pin out of the
  draft, as a draft made before pins (it fails when the draft holds no such pin, and leaves a draft with no pin in
  format 1, as ctxm writes one). The library is a tempdir outside the home, so `expected_runs::refused` and
  `refused_despite_yes` snapshot it beside the project or the home.
- A project with a template pinned to a version and one to a commit, for `update <template>[@<version>] [--commit]`:
  `update_pins_sandbox::coding_at_2_1_b()` (`coding` released at 2.1-a, 2.1-b, 2.0 and updated to 2.1-b, `nix` never
  released); `planned` reads a command's dry-run identifier; `expected_runs::agreed` runs a step that asks.
- A project with the user's own files under a template, for `unapply` and `diff --original`:
  `unapply_sandbox::applied_team()` (`../../cli/unapply-command/README.md`); `registry(&sandbox)` reads
  `registry_file()`, `make_plain`, `make_executable`, `is_executable` handle the flag.
- Several projects of one home and library, for `update --all`: `update_all_sandbox::Machine::with_projects(names)`
  applies `rust` to `<home>/<name>` each (registering them); `ApplySandbox::answering_in(folder, ..)` runs `ctxm -C
  <folder>` and `apply_sandbox::snapshot_of(folder)` snapshots any folder.
- A project with its own `.claude/settings.json` and `.mcp.json`, for the JSON journey (REQ-005):
  `json_sandbox::applied()` applies template `tools`; `squeezed(text)` is there too (steps answer `y` through
  `expected_runs::agreed`). `cli_json_journey.rs` is the apply/update/unapply demo, `cli_json_resolved_journey.rs`
  the owner's v0.5.0 smoke test, `cli_json_array_replace.rs` pins an array entry replaced on one or both sides.
- Streams: `ApplySandbox::answering_with_stdout_not_open` and `_discarded` (descriptor 1 closed, or the null device
  read-write), `run_without_library`; for non-UTF-8 arguments or a stdout of its own, a test runs
  `ApplySandbox::command_with_os_arguments(&[&OsStr])` (or `command_ending_with_os_argument(&[&str], &OsStr)`, when
  only the last argument is not UTF-8) with `apply_sandbox::answered(command, answers)`.
- The shared runners are in `expected_runs`: `ok` (empty stdin, exit 0), `agreed` (answers `y`, exit 0), `refused`
  and `refused_naming` (empty stdin, exit 1, nothing changed in the project and library), `refused_despite_yes`
  (answers `y`, exit 1, nothing changed in the home and library). A test file uses them where they fit; a runner
  several files need goes there. A file whose case none fits keeps a runner of its own, for example `assert_refused`
  in `cli_template_folder.rs`, `cli_template_refusals.rs`, `cli_template_release_refusals.rs`,
  `cli_update_all_refusals.rs`, `cli_config_staged_refusals.rs` and `cli_config_files.rs`, `refused_with` in
  `cli_update_refusals.rs`, `refused_at` in `cli_pin_commit_refusals.rs`, and `refused_and_unwritten` in
  `cli_draft_values.rs`.
