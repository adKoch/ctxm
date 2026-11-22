---
covers: [tests/e2e/src/**, tests/e2e/release/**, web/stub/**, web/scripts/**, scripts/browser/**]
reviewed: 2026-11-22
---
# Helper tools and probes

The tools that build a scenario to check, how a probe is written and where it goes, and how a probe becomes a test.

## The tools
| Tool | Expresses |
|---|---|
| `ctxm_e2e` sandboxes (`tests/e2e/src/`): `cli_sandbox`, `apply_sandbox`, `update_sandbox`, `unapply_sandbox`, `update_all_sandbox`, `json_sandbox` | a throwaway home, library and project; runs the real binary with piped answers; snapshots a folder |
| `managed_project`, `library_repo`, `claude_library`, `copy_support`, `merge_support`, `rendering_support` | a project with a recorded history (some files conflicted), a library repository, a template to copy, a merge or render case |
| `release_tags`, `released_templates`, `legacy_sandbox` | a library with releases, hostile tags among them, and a project locked by 0.7 (Release fixtures) |
| `server_sandbox::Served`, `served_machine::ServedMachine` | `ctxm serve --port 0`, raw HTTP, two registered projects |
| `tests/e2e/release/journey.sh`, `scenarios.sh` | scripted journeys against a release binary |
| Golden vectors | a merge case as files (`../development/golden-vectors/README.md`) |
| The contract stub, `web/stub/` | the API from the contract's examples, for the UI (`../web-ui/checks/stub-and-tests.md`) |
| Browser drivers, `scripts/browser/` (`scripts/browser-check.sh`) | the web UI of `ctxm serve` in the flake's Chromium: fixtures (a conflicted project, hostile names), page helpers (click by text, keys, sizes, themes, contrast), CSP counts (`../web-ui/checks/browser-drivers/README.md`) |
| Probe crate | a throwaway binary crate on `ctxm-core` for one function (`../development/git-work/worktrees.md`) |

What each does in detail: `e2e.md`. There are no state dump or diff tools beyond the sandboxes' snapshots and
`ctxm diff`.

## Release fixtures
One call per case (REQ-010). A release call takes the library and a `ReleaseTag`: `ReleaseTag::on(&commit, "coding",
"2.0")` is a hand-made tag without a time, `.at(100)` adds one.
- `release_tags`: `release`, `release_packed` (in `packed-refs`), `move_release`; on no commit `release_on_tree`,
  `release_on_blob`, `release_following_branch`; `release_without_tagger`; `tag_outside_grammar` (`coding@../x`).
- `released_templates`: `commit_template` and `release_template` write the template too (a name prefix is
  `coding-extra` released); `release_each(&library, &CODING_AS_ACCEPTED)` gives the acceptance order,
  `CODING_TIMES_AGAINST_COMMITS` one only the tags' times give; `versions_listed` reads it back.
- `legacy_sandbox::locked_by_0_7()`: a project locked by 0.7.

Adding a case: read `release_tags.rs`, then `released_templates.rs`, then `legacy_sandbox.rs`.
- Another hostile target is a function in `release_tags/targets.rs` that picks the object and calls `add_tag`;
  another scenario is a `const` list of `TemplateRelease` beside `CODING_AS_ACCEPTED`.
- Keep: names are checked by the core's grammar (a `ReleaseTag` panics outside it, `tag_outside_grammar` inside it);
  a `packed-refs` line goes through `release_tags/packed.rs`, as git refuses to create such names; `legacy_sandbox`
  holds 0.7's lock and registry itself and never calls the binary or the core, which write the newest lock.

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
Add it to `tests/e2e/src/` (shared by every test, never copied or loaded with `#[path]`) or `web/stub/`, in the
same task as the first test that needs it, and list it in `e2e.md`. A browser helper goes into `scripts/browser/lib/`
(`../web-ui/checks/browser-drivers/extending.md`).
