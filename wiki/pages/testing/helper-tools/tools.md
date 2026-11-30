---
covers: [tests/e2e/src/**, crates/core/src/history/tests/pin_support.rs, tests/e2e/release/**, web/stub/**, web/scripts/**, scripts/browser/**, scripts/probe-*.sh, scripts/write-code-point.sh]
reviewed: 2026-11-30
---
# The helper tools

The tools that build a scenario to check, one row each, and what each expresses.

| Tool | Expresses |
|---|---|
| `ctxm_e2e` sandboxes (`tests/e2e/src/`): `cli_sandbox`, `apply_sandbox`, `update_sandbox`, `unapply_sandbox`, `update_all_sandbox`, `json_sandbox`, `draft_sandbox`, `expected_runs` | a throwaway home, library and project; runs the real binary with piped answers; snapshots a folder; names the home's paths (`Sandbox::data_folder()`, `registry_file()`, `default_library()`) |
| `managed_project`, `library_repo`, `claude_library`, `copy_support`, `merge_support`, `rendering_support` | a project with a recorded history (some files conflicted), a library repository and its layout (`library_repo::manifest_path`, `fragment_path`, `template_folder`, `TEMPLATES_FOLDER`, `FRAGMENTS_FOLDER`), a template to copy, a merge or render case |
| `release_tags`, `released_templates`, `release_writing`, `legacy_sandbox` | a library with releases, hostile tags among them, a release stored through the adapter, and a project locked by 0.7 (`../library-probes/release-fixtures.md`; `draft_sandbox` holds a second, `own_part_locked_by_0_7`) |
| `lock_pins`, `object_ids`, `two_versions`, `unread_clashes` | a lock pinned to a version, a moved or gone release or a hostile id; the objects such an id is made of; a library with two versions of a template clashing; a clash that stays unread (`../e2e/fixtures-with-releases.md`) |
| `history/tests/pin_support.rs`, `plan_clash_support.rs` (core) | a `MemoryProject` whose lock records a pin; plans over a library with a clash (`../../core/history/version-pins/extending.md`) |
| `server_sandbox::Served`, `served_machine::ServedMachine` | `ctxm serve --port 0`, raw HTTP, two registered projects |
| `tests/e2e/release/journey.sh`, `scenarios.sh` | scripted journeys against a release binary |
| Golden vectors | a merge case as files (`../../development/golden-vectors/README.md`) |
| The contract stub, `web/stub/` | the API from the contract's examples, for the UI (`../../web-ui/checks/stub-and-tests.md`) |
| Browser drivers, `scripts/browser/` (`scripts/browser-check.sh`) | the web UI of `ctxm serve` in the flake's Chromium: fixtures (a conflicted project, hostile names), page helpers (click by text, keys, sizes, themes, contrast), CSP counts (`../../web-ui/checks/browser-drivers/README.md`) |
| Probe scripts, `scripts/probe-*.sh` | what no saved test can hold: the 0.7 fixture against ctxm 0.7.0, colour on a terminal (`docs/scripts.md`, Probe tools) |
| Probe crate | a throwaway binary crate on `ctxm-core` for one function (`../../development/git-work/worktrees.md`) |
| `scripts/write-code-point.sh <file> <line> <code point>` | a character written from its code point at the start of a line of a file of the checkout, because a tool input turns a `\uXXXX` into the character before any script reads it; a bidirectional one is then found by `scripts/check-hidden-characters.sh` (`docs/scripts.md`, Writing a code point) |

What each does in detail: `../e2e/README.md`. There are no state dump or diff tools beyond the sandboxes' snapshots and
`ctxm diff`.
