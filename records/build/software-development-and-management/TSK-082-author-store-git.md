---
id: TSK-082
title: "Library: store a template written from scratch as one commit"
status: completed
requirement: REQ-004
release: 0.4
milestone: 1
branch: task/TSK-082-author-store-git
depends_on: [TSK-081]
scope: [crates/library-git/src/write.rs, crates/library-git/src/write/**, crates/library-git/src/lib.rs, crates/library-git/src/tests.rs, crates/library-git/src/tests/author*.rs, crates/server/src/api/refusal.rs, tests/e2e/tests/library_author*.rs, wiki/pages/core/library/**, wiki/pages/core/authoring.md, wiki/pages/core/storing-authored-templates.md, wiki/pages/core/README.md, wiki/pages/testing/git-writer-probes.md, wiki/pages/architecture/ports-and-adapters.md]
wiki:
  - wiki/pages/architecture/ports-and-adapters.md   # the port the adapter implements
  - wiki/pages/core/library/git-dependencies.md   # what the git adapter links and brings in
  - wiki/pages/core/library/storage-and-pins.md   # the library's layout and commits
  - wiki/pages/testing/git-adapter-probes.md   # reading probes for the same adapter
  - wiki/pages/testing/library-path-probes.md   # hostile paths and names
  - wiki/pages/server/local-server.md   # where core errors become refusal words (api/refusal.rs)
  - wiki/pages/testing/e2e.md   # the one e2e test
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/core/library/editing-descriptions.md   # closest model: one commit, the write order, stale and unsaved refusals
- wiki/pages/core/authoring.md   # the AuthorPlan this task stores: writes, removals, manifest, message, refusals
- wiki/pages/testing/git-writer-probes.md   # the probes a git write must pass (index.lock, detached HEAD, modes, autocrlf)
- wiki/pages/core/library/writing-copies.md   # store_copy on GitLibrary, the fragments it writes

## Goal
The git library stores a planned new template, or an edit of a local template, as one commit. A save is refused
when the library moved since it was read, or when the user has uncommitted work in a file it would change. Own
fragments the template no longer uses are removed in the same commit (REQ-004 §4; ADR-019 §2–3).

## Acceptance criteria
```gherkin
Scenario: a new template is one commit
  Given a planned new template
  When it is stored
  Then the library has one new commit with its template.toml and fragments, status is clean, and ctxm templates and flatten see it

Scenario: an edit is one commit and keeps everything else
  Given a planned edit of a local template read at commit C
  When it is stored
  Then one commit changes only that template's files, removes only the own fragments the plan lists, and the files of other templates are untouched

Scenario: stale and unsaved saves are refused
  Given the library moved since C, or uncommitted user work in a file the save would change
  When it is stored
  Then nothing is written, the refusal says why, and the user's work is kept

Scenario: a failure writes nothing
  Given a locked index or a commit that fails
  When it is stored
  Then the library, its working tree and its index are as before

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, and the copy and description writes behave as before
```

## Constraints
- ADR-019; the write order and refusals of the description save (TSK-070, wiki editing-descriptions.md). Modes:
  an executable fragment keeps its bit.

## Out of scope
- The CLI and the API.

## Testing notes
- Library-git tests against a temporary library; the git writer probes (index.lock, detached HEAD, modes,
  autocrlf, a concurrent stage); one e2e test.

## Release notes
- None (internal).

## Log
- 2026-11-01: written by the Leader from REQ-004 and the v0.4 plan (approved by the owner, 2026-11-01: "approved").
  Librarian references before dispatch.
- 2026-11-01: librarian batch d62a6ec set `wiki:` and Must read. Flags: no editor model page until TSK-085 (recheck TSK-086/087 Must read after it merges); web-ui/screens/ is full (10 items).
- 2026-11-02: scope extended by the Leader: wiki/pages/core/authoring.md, wiki/pages/core/README.md (TSK-081 put the authoring page outside core/library/, which is full). Librarian asked to recheck references for authoring.md.
- 2026-11-02: librarian references batch a2bff21: authoring.md added to Must read. Dispatched to worker (worktree), milestone 1 wave 2.
- 2026-11-02: submitted 73386b6 (build, lint, test, check-wiki ok; 1 e2e test; author tests under umask 077/002/022).
- 2026-11-02: scope extended by the Leader: wiki/pages/core/storing-authored-templates.md (new page; core/library/ is full).
- Wiki: must-read wiki/pages/core/library/editing-descriptions.md — the write order (checks, tree, file, index, commit) and the Unsaved rule (index entry and disk bytes must be the committed version, no symlink), reused here.
- Wiki: must-read wiki/pages/core/authoring.md — AuthorPlan fields: writes only differing files, removals are own files under `<name>/`, `changes_nothing()` means no commit.
- Wiki: must-read wiki/pages/testing/git-writer-probes.md — the cached index must be re-read before each check and stage (`fresh_index`, `forget` after a failed write); run the mode tests under umask 022, 002 and 077.
- Wiki: must-read wiki/pages/core/library/writing-copies.md — executable files get an execute bit wherever they have the read bit (umask respected); 100755 or 100644 in the commit and the index.
- Wiki: read wiki/pages/development/rust-workspace.md, wiki/pages/testing/e2e.md, wiki/guidelines.md (folder limit: core/library is full at 10 items, so the new page went to core/)
- Wiki: created wiki/pages/core/storing-authored-templates.md
- Wiki: updated wiki/pages/core/README.md, wiki/pages/core/authoring.md, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/testing/git-writer-probes.md
- Wiki: saved ~15 min (editing-descriptions.md, git-writer-probes.md) | cost ~3 min (where a new page fits: core/library full, authoring.md and git-writer-probes.md near 600 words)
- 2026-11-02: to reviewer, review round 1/3.
- 2026-11-02: review round 1/3: PASS on 73386b6 (4 non-blocking: probes page link, hand-made plan writes not checked under `<name>/`, `write` at 30 lines, repeated write helpers).
- Wiki: must-read wiki/pages/core/library/editing-descriptions.md — the write order (checks, blob and tree, working-tree file, index, commit) and Unsaved = the index entry and the disk bytes are the committed version, reached through no symlink; `store_template` follows both.
- Wiki: must-read wiki/pages/core/authoring.md — removals are files under `<name>/` only, and `changes_nothing()` means no commit; checked in `check_names` and in `write.rs` `store_template`.
- Wiki: must-read wiki/pages/testing/git-writer-probes.md — mode tests must hold under umask 022/002/077 and compare execute bits, not exact modes; I re-ran them under 077.
- Wiki: must-read wiki/pages/core/library/writing-copies.md — an executable gets an execute bit wherever it has the read bit, and 100755/100644 in the commit and the index; `apply_mode` and the mode test match this.
- Wiki: also used wiki/pages/architecture/ports-and-adapters.md, .claude/rules/clean-code.md
- Wiki: saved ~10 min (editing-descriptions.md, git-writer-probes.md)
- Proposed: records/build/software-development-and-management/proposed/git-library-doc-two-writes.md (the doc comment in `crates/library-git/src/library.rs` lines 17-18 still says "Only the two writes touch" the working tree and index; it is out of scope for TSK-082)
- Proposed: records/build/software-development-and-management/proposed/library-git-write-helpers-repeated.md (repeated `placement()`, execute-bit rule, unsaved check and `changed_paths` helper)
