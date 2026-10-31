---
id: TSK-070
title: "Core + library: a template's description can be changed, as one commit"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-070-edit-description-core
depends_on: []
scope: [crates/core/src/library/manifest.rs, crates/core/src/library/writer.rs, crates/core/src/library/tests/format.rs, crates/core/src/library/tests/memory_store.rs, crates/library-git/src/write.rs, crates/library-git/src/write/**, crates/server/src/api/refusal.rs, crates/library-git/src/tests.rs, crates/library-git/src/tests/describe.rs, tests/e2e/tests/library_description.rs, wiki/pages/core/library/**]
wiki:
  - wiki/pages/core/library/joining.md   # TSK-069 stores a description at compose with the same writer
  - wiki/pages/core/library/templates.md   # template.toml fields
  - wiki/pages/architecture/ports-and-adapters.md   # the LibraryWriter port
  - wiki/pages/testing/probe-matrices.md   # hostile text cases
  - wiki/pages/testing/e2e.md   # e2e test layout
  - wiki/pages/cli/library-and-config.md   # ctxm templates, which reads descriptions
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/writing-copies.md   # closest model: one commit in the git library, refusals, index handling
- wiki/pages/core/library/template-toml.md   # template.toml format: the description and the bytes to keep
- wiki/pages/core/library/storage-and-pins.md   # subscribed libraries are read-only (ADR-005)

[reviewer, tester]
- wiki/pages/testing/git-writer-probes.md   # probes of the git writer

## Goal
A local template's description can be replaced with Markdown text of several lines and stored as one library
commit, refused when the library changed since it was read, so the UI can offer Edit / Save (REQ-003 §2.3).

## Acceptance criteria
```gherkin
Scenario: a description is saved as one commit
  Given a local template t and the library at commit C
  When I save a new description of several lines for t, read at C
  Then the library has one new commit that changes only t's description, and reading t gives the new text exactly

Scenario: a stale save is refused
  Given the library moved on since commit C
  When I save a description read at C
  Then nothing is written and the refusal says the library changed

Scenario: only an existing local template is changed
  Given a name that is no local template
  When I save a description for it
  Then nothing is written and the refusal says the template is unknown

Scenario: other content is kept
  Given t's template.toml with comments, entries, links and variables
  When its description changes
  Then everything else in the file is byte for byte the same

Scenario: the CLI reads multi-line descriptions
  Given a library whose descriptions span several lines
  When I run ctxm templates and the other library commands
  Then they work, and scripts/check.sh passes
```

## Constraints
- The core does no IO (ADR-002); the write goes through the library writer (ADR-005: subscribed content is changed
  only by copying). Hostile text (control characters, TOML quotes, hidden characters) is stored and read back
  exactly or refused with a reason.

## Out of scope
- Composing (TSK-069 stores a description at compose). The HTTP API and the screens (TSK-072, TSK-074).

## Testing notes
- Core unit tests; the git library tests against a temporary library; one e2e test that saves and reads back.

## Release notes
- A template's description can be changed.

## Log
- 2026-10-31: written by the Leader from REQ-003 and the v0.3 plan (approved by the owner, 2026-10-31: "approved").
  Librarian references before dispatch.
- 2026-10-31: scope set so it does not overlap TSK-069 (wave 1): no new core module (`library/mod.rs` is TSK-069's);
  this task owns the library-git test registry `src/tests.rs`.
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-10-31: dispatched to worker (worktree), milestone 2 wave 1.
- 2026-10-31: worker Exception (input-required, nothing committed): (1) new refusals (stale, unknown, unsaved changes)
  need a match arm in `crates/server/src/api/refusal.rs`, outside scope; (2) subscribed templates cannot be named,
  since subscriptions do not exist yet (ADR-005 "later"; only `local/`). Worker's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — a store is one commit on the checked-out branch with parent = HEAD; every write reads the index fresh from disk; a moved HEAD is refused by libgit2.
  Wiki: must-read wiki/pages/core/library/template-toml.md — unknown keys are refused, and `[template]` holds `description` and `forked-from`.
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — only the `local/` section exists; `sub/<name>/` subscriptions are "later" (ADR-005), which is where blocker 2 comes from.
  Wiki: read wiki/pages/core/library/joining.md
  Wiki: missing how a subscribed template is named or recognised before subscriptions exist
  Wiki: cost ~5 min (searching for any existing subscription or read-only template concept in code, ADRs and the API)
  Leader decision (within REQ-003): (1) option (a): `crates/server/src/api/refusal.rs` added to scope (TSK-072, which
  also has it, runs after this task); (2) every template that exists today is local and editable, so the
  "subscribed" scenario is replaced by "a name that is no local template is refused"; the read-only refusal comes
  with subscriptions (ADR-005). Worker continued.
- 2026-10-31: interrupted by the usage limit, resumed. Submission e572bcb (`Manifest::replace_description`,
  `LibraryWriter::store_description`; new `WriteError` variants Stale/UnknownTemplate/Unsaved/Template mapped in
  refusal.rs to 409 library-changed, 404 template-not-found, 409 unsaved-changes; other bytes kept by span; hostile
  text stored escaped; checks pass). Two child modules (`manifest/description.rs`, `tests/format/description.rs`)
  under scoped files, to keep files under 200 lines: Leader accepts them as in scope (no overlap with TSK-069).
  Worker's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — order "checks, tree objects, working-tree files, index, commit" and reading the index fresh from disk; the description save follows both
  Wiki: must-read wiki/pages/core/library/template-toml.md — unknown keys are refused and `[template]` holds `description`/`forked-from`, so a `template` table can only be a header table, an inline table or dotted keys
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — only `local/templates/<name>/template.toml` exists and a symlinked template.toml is not listed; a name without a regular file there is `UnknownTemplate`
  Wiki: read wiki/pages/core/library/joining.md
  Wiki: read wiki/pages/testing/e2e.md
  Wiki: read wiki/pages/development/rust-workspace.md
  Wiki: read wiki/pages/development/working-in-worktrees.md
  Wiki: created wiki/pages/core/library/editing-descriptions.md
  Wiki: updated wiki/pages/core/library/README.md, template-toml.md, writing-copies.md, storage-and-pins.md
  Wiki: missing what a toml_edit `Table::span()` covers (the whole table, not the header); now in editing-descriptions.md
  Wiki: saved ~10 min (writing-copies.md) | cost ~5 min (toml_edit table span semantics)
  Proposed: records/build/software-development-and-management/proposed/writer-docs-after-descriptions.md
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: main de5903c merged into the branch by the worker (999ede9; template-toml.md conflict kept both lines;
  editing-descriptions.md corrected: compose writes its description with toml_edit). Checks pass. Worker notes: a
  description stored at compose keeps invisible characters (e.g. U+202E) raw, while `replace_description` escapes
  them; both read back exactly (Leader: to triage as a proposed correction after review). Worker's lines:
  Wiki: updated wiki/pages/core/library/template-toml.md (merge: both sides kept)
  Wiki: updated wiki/pages/core/library/editing-descriptions.md (TSK-069's compose writes its description with toml_edit, not through replace_description)
  Wiki: also used crates/core/src/library/copy/template_text.rs (TSK-069) and toml_write 0.1.2's string escaping, to check the compose line
  Leader: filed proposed/description-escaping-one-way.md (found by the TSK-070 worker) for triage.
- 2026-10-31: review round 1 PASS on 999ede9 (probes: index.lock, concurrent staging, detached HEAD, modes,
  autocrlf, prefix read_at all held). Non-blocking: (1) issue: a committed symlinked template.toml fails as
  `Failed` (500) though the wiki says `UnknownTemplate` (404) → Leader filed proposed
  `symlinked-template-save-not-found`; (2) `is_hidden` rebuilt via escaping (make `paths::is_hidden` pub(crate) when
  in scope); (3) compose vs save escaping → already proposed `description-escaping-one-way`. Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — order "checks, tree objects, working-tree files, index, commit", with the index read fresh from disk; `Describing::run` and `stage` follow it (`fresh_index` before the check and before each stage)
  Wiki: must-read wiki/pages/core/library/template-toml.md — `[template]` holds only `description`/`forked-from`, and unknown keys are refused, so the re-parse equality guard catches any splice that adds a key
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — a symlinked template.toml is not listed; this led to finding 1
  Wiki: must-read wiki/pages/testing/git-writer-probes.md — index.lock held, another handle staging after the first load (sleep about 1 s), detached HEAD, modes, autocrlf; all probed against the description save and all held
  Wiki: read wiki/pages/core/library/editing-descriptions.md, .claude/rules/clean-code.md
  Wiki: missing how a reviewer can probe a write without adding tests to the crate (a scratch probe crate); noted in agents/reviewer/git-writer-scratch-probe-crate.md
  Wiki: saved ~10 min (git-writer-probes.md) | cost ~10 min (setting up an out-of-tree probe crate against the workspace lockfile)
- 2026-10-31: merged into main.
