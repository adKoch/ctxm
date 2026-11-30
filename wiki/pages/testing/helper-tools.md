---
covers: [tests/e2e/src/**, crates/core/src/history/tests/pin_support.rs, tests/e2e/release/**, web/stub/**, web/scripts/**, scripts/browser/**, scripts/probe-*.sh]
reviewed: 2026-11-30
---
# Helper tools and probes

The tools that build a scenario to check, how a probe is written and where it goes, and how a probe becomes a test.

## The tools
| Tool | Expresses |
|---|---|
| `ctxm_e2e` sandboxes (`tests/e2e/src/`): `cli_sandbox`, `apply_sandbox`, `update_sandbox`, `unapply_sandbox`, `update_all_sandbox`, `json_sandbox`, `draft_sandbox`, `expected_runs` | a throwaway home, library and project; runs the real binary with piped answers; snapshots a folder; names the home's paths (`Sandbox::data_folder()`, `registry_file()`, `default_library()`) |
| `managed_project`, `library_repo`, `claude_library`, `copy_support`, `merge_support`, `rendering_support` | a project with a recorded history (some files conflicted), a library repository and its layout (`library_repo::manifest_path`, `fragment_path`, `template_folder`, `TEMPLATES_FOLDER`, `FRAGMENTS_FOLDER`), a template to copy, a merge or render case |
| `release_tags`, `released_templates`, `release_writing`, `legacy_sandbox` | a library with releases, hostile tags among them, a release stored through the adapter, and a project locked by 0.7 (`library-probes/release-fixtures.md`; `draft_sandbox` holds a second, `own_part_locked_by_0_7`) |
| `lock_pins`, `object_ids`, `two_versions`, `unread_clashes` | a lock pinned to a version, a moved or gone release or a hostile id; the objects such an id is made of; a library with two versions of a template clashing; a clash that stays unread (`e2e/fixtures-with-releases.md`) |
| `history/tests/pin_support.rs`, `plan_clash_support.rs` (core) | a `MemoryProject` whose lock records a pin; plans over a library with a clash (`../core/history/version-pins/extending.md`) |
| `server_sandbox::Served`, `served_machine::ServedMachine` | `ctxm serve --port 0`, raw HTTP, two registered projects |
| `tests/e2e/release/journey.sh`, `scenarios.sh` | scripted journeys against a release binary |
| Golden vectors | a merge case as files (`../development/golden-vectors/README.md`) |
| The contract stub, `web/stub/` | the API from the contract's examples, for the UI (`../web-ui/checks/stub-and-tests.md`) |
| Browser drivers, `scripts/browser/` (`scripts/browser-check.sh`) | the web UI of `ctxm serve` in the flake's Chromium: fixtures (a conflicted project, hostile names), page helpers (click by text, keys, sizes, themes, contrast), CSP counts (`../web-ui/checks/browser-drivers/README.md`) |
| Probe scripts, `scripts/probe-*.sh` | what no saved test can hold: the 0.7 fixture against ctxm 0.7.0, colour on a terminal (`docs/scripts.md`, Probe tools) |
| Probe crate | a throwaway binary crate on `ctxm-core` for one function (`../development/git-work/worktrees.md`) |

What each does in detail: `e2e/README.md`. There are no state dump or diff tools beyond the sandboxes' snapshots and
`ctxm diff`.

## Writing and running a probe
- A probe is a script, a probe crate or an e2e-style test written for one question. Its script and output go in the
  task's folder `ctxm/tmp/<task-name>/` (git ignores it); the shell limits and the probe-crate recipe are in
  `../development/git-work/worktrees.md`.
- What to try per area: `probes/README.md`, `method/probe-matrices.md`, `method/probing-refusals.md`, `library-probes/`.
- Stop what you started by its PID, never by name (`.claude/rules/ctxm-project.md` rule 4).

## From probe to test
A probe that finds a defect becomes a test in the layer where the defect lives (`tests-and-tags.md`): a golden
vector for a merge, a unit test for a function, an e2e case for a command or a refusal. The project has no named-break
gate and no tag; the reviewer decides which probe stays. A probe that passes is not saved.

## A missing tool
Add it to `tests/e2e/src/` (shared by every test, never copied or loaded with `#[path]`) or `web/stub/`, in the same
task as the first test that needs it, and list it in `e2e/README.md`. A fixture built ahead of its tests (the release
fixtures, REQ-010 3T) is the planned exception: its own item says which later item uses it. A browser helper goes into
`scripts/browser/lib/` (`../web-ui/checks/browser-drivers/extending.md`).

A probe asked again that no test can hold becomes a probe script: copy `scripts/probe-terminal-colour.sh`, write only
into the run's folder, follow `../development/scripts/probe-tools.md`.
