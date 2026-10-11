---
id: TSK-022
title: Join by copy — compose a new template from copies of others, recorded with forked-from, in one library commit
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-022-join-by-copy
depends_on: [TSK-012]
scope: [crates/core/src/library/** (new copy module, a write port next to `store.rs`; not `variables.rs`, `markdown`), crates/library-git/**, tests/fixtures/library/**, Cargo.toml (dependency lines), Cargo.lock, wiki/pages/core/library/**, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/glossary/library-terms.md, wiki/pages/testing/git-adapter-probes.md, wiki/pages/testing/library-path-probes.md]
wiki:
  - wiki/pages/core/library/joining.md   # join by copy as decided (forked-from, never followed); update it with the final shape
  - wiki/pages/core/library/storage-and-pins.md   # git layout, pinning at a commit, read-only adapter, git2 only
  - wiki/pages/testing/git-adapter-probes.md   # trees, symlinks and git-less runs to try on the adapter's new write path
  - wiki/pages/testing/library-path-probes.md   # path inputs for the new template name and copied fragment paths
  - wiki/pages/development/working-in-worktrees.md   # Cargo.lock merges with parallel tasks; shell limits; probe crates
  - wiki/pages/testing/tiers.md   # what the tester runs, including PATH stripped of git
  - wiki/pages/glossary/library-terms.md   # template, fragment, link, forked-from
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 2)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/template-toml.md   # closest model for the core side (TSK-010): template.toml, flattening, canonical paths, the `forked-from` line to finalise
- wiki/pages/architecture/ports-and-adapters.md   # ADR-002/009: the read-only LibraryStore the new write port sits next to; git2 only
[worker]
- wiki/pages/core/library/storage-and-pins.md   # closest model for the adapter side (TSK-012): GitLibrary, layout under local/, tree-only reads

## Goal
The owner can "quickly compose a new one" (ADR-003): a new template made by copying one or more existing templates at
their pinned commits. The copy owns its fragments (later edits to the sources do not reach it), records where it came
from in `forked-from`, and lands in the library as one commit — or not at all.

## Acceptance criteria
```gherkin
Scenario: a template is composed by copying two others
  Given templates "rust" and "game" in the library at commit C
  When a new template "my-game" is composed by copying them in that order
  Then "my-game" flattens to the same entries, in the same order, as a template linking "rust" then "game" did at C
  And its template.toml has no links and records forked-from for both sources with commit C

Scenario: the copy owns its fragments
  Given "my-game" was composed by copying "rust"
  When a fragment of "rust" is changed and committed
  Then "my-game" still flattens to the original fragment bytes

Scenario: the copy is one library commit
  When the copy is written to the git library
  Then exactly one new commit holds the new template and its fragments, with a message naming the sources
  And the user's uncommitted changes elsewhere in the library's working tree are untouched

Scenario: nothing is written when the copy cannot be made
  Given a new template name that already exists, or is not a canonical name, or a source that does not exist
  When the copy is requested
  Then an error names the reason and the library has no new commit and no new files

Scenario: variables come along
  Given sources with variable defaults, the later source overriding a shared name
  When they are copied
  Then the new template's [variables] hold the merged defaults, as flattening would give them
```

## Constraints
- Composing is pure core work (a plan: template.toml text plus fragment bytes and paths); writing is the adapter's,
  through a new write port (ADR-002). The git adapter writes with `git2` only (ADR-009).
- Decide `forked-from`'s final shape (TSK-010 reserved it; e.g. an array of `"<template>@<commit>"`) and where copied
  fragments live (e.g. under the new template's own path, so names cannot collide); document both.
- Names and paths in the canonical form (TSK-010); the copy's entries keep their targets, merge types and `render`.
- Library working tree: decide and document how the new commit relates to the checked-out branch, index and working
  tree (e.g. commit to the current branch and write the new files to the working tree too, refusing if any path
  already exists there); never touch unrelated paths.

## Out of scope
- Join by link (exists); the CLI or web UI for composing (later); remotes.

## Testing notes
Use the fixture library in a throwaway repository built with `git2`; check `git status`-equivalent cleanliness with
`git2` after the copy.

## Release notes
Templates can be composed by copy: a new, independent template that remembers where it came from.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 2; split out of TSK-012).
- 2026-10-11: librarian batch 7c1d94b set `wiki:` and Must read. Dispatched to worker (worktree).
- 2026-10-11: submission 174a2a1 on task/TSK-022-join-by-copy. Worker's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — `forked-from` was reserved as a string, flattening ignores it, and canonical paths come from `check_relative`.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the core knows no adapters, the git adapter uses git2 only, and `LibraryStore` was read-only.
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — layout is `local/templates/<name>/template.toml` and `local/fragments/<path>`, symlinks are never followed, tests build repositories with git2 and pass without `git`.
  Wiki: read wiki/pages/core/library/joining.md, wiki/pages/testing/git-adapter-probes.md, wiki/pages/testing/library-path-probes.md, wiki/pages/development/working-in-worktrees.md, wiki/pages/glossary/library-terms.md
  Wiki: updated wiki/pages/core/library/joining.md, wiki/pages/core/library/storage-and-pins.md, wiki/pages/core/library/template-toml.md, wiki/pages/core/library/README.md, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/glossary/library-terms.md, wiki/pages/testing/git-adapter-probes.md, wiki/pages/testing/library-path-probes.md
  Wiki: saved ~5 min (working-in-worktrees.md) | cost ~8 min (finding how to run commands under the worktree's shell and git-name filter; the no-git PATH run needed a script file that sources `scripts/lib/common.sh`)
  Dependency: none
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (3 blocking: libgit2's cached index is stale — a change the user staged meanwhile gets unstaged; a failed `index.write()` leaves entries in the cached index that the next copy commits; a directory fragment plus a file in it yields a duplicate path and a misleading IO error. Non-blocking: detached HEAD moves without a branch; copies lose the executable bit → proposed; size-limit markers; stale doc). Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — `forked-from` was reserved and flattening ignores it; canonical paths come from `check_relative` (used to check the array shape and the old string refusal, and that the writer re-checks names)
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the core knows no adapters and the git adapter uses git2 only (ADR-002/009); `LibraryWriter` sits beside the read port
  Wiki: read wiki/pages/development/working-in-worktrees.md, wiki/pages/testing/git-adapter-probes.md, wiki/pages/core/library/joining.md, ADR-003, ADR-005, ADR-008, ADR-009
  Wiki: missing libgit2's cached repository index (stale after another tool writes it; keeps entries after a failed `write()`). Note left in agents/reviewer/libgit2-cached-index-probe.md
  Wiki: saved ~10 min (working-in-worktrees.md: probe crate layout and own CARGO_TARGET_DIR) | cost ~3 min (no python3 in the shell; appended to the probe with a heredoc)
  Proposed: records/build/software-development-and-management/proposed/library-file-mode-not-carried.md
- 2026-10-11: Leader decisions: item 4 — refuse a detached HEAD with a clear error (nothing written); item 5 — stays proposed, scheduled before TSK-013 (apply) because P1/ADR-008 apply to linked fragments too; joining.md states the limitation now; item 6 — the extra wiki pages are accepted (scope widened); items 7–8 — do them. Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission 3f7a18b (3 blocking fixed; 4, 5 (doc), 7, 8 done). Worker's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — `forked-from` is ignored by flattening and paths use the canonical form from `check_relative`.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — `LibraryWriter` sits next to `LibraryStore`, and the adapter uses git2 only.
  Wiki: must-read wiki/pages/core/library/storage-and-pins.md — layout is `local/templates` and `local/fragments`, symlinks are never followed, and tests pass without `git`.
  Wiki: updated wiki/pages/core/library/joining.md (fresh index, detached `HEAD`, mode 100644 limit, files copied once), wiki/pages/testing/git-adapter-probes.md (stale-index, lock and detached-`HEAD` probes)
  Wiki: read wiki/pages/development/working-in-worktrees.md
  Wiki: saved ~5 min (working-in-worktrees.md; the no-git script from round 0 was reused) | cost ~4 min (trimming `joining.md` under the 600-word limit)
  Dependency: none
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (new tests for items 1–2 fail on 174a2a1, so they reproduce the bugs; all probe scenarios fixed. Non-blocking: `a_path_staged_elsewhere…` passes on the old code too — its staged file must also be removed from disk to isolate the index check → proposed). Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/template-toml.md — flattening ignores `forked-from` (an array now); canonical paths come from `check_relative`, which the writer checks again
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the core knows no adapters; `LibraryWriter` sits beside `LibraryStore`; git2 only (ADR-009)
  Wiki: read wiki/pages/core/library/joining.md, wiki/pages/testing/git-adapter-probes.md, wiki/pages/development/working-in-worktrees.md
  Wiki: also used agents/reviewer/libgit2-cached-index-probe.md (round-1 note; I appended how to check that a new test fails on the old commit, and the staged-path test trap)
  Wiki: saved ~10 min (working-in-worktrees.md: probe crate and `git archive` into tmp-task for an old commit) | cost ~0 min
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
