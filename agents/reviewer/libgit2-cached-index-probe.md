# libgit2: the repository's cached index (TSK-022 review, round 1)

`Repository::index()` returns the repository-owned index, loaded once and never re-read from disk by itself.

- A write path that calls `repository.index()`, adds entries and `write()`s it can **drop changes another tool
  staged since the index was first loaded** (probed: user stages `user-staged.txt` with a second `Repository`
  handle after the adapter's index was loaded by an earlier refused copy; after the copy the file is untracked
  again, `WT_NEW` instead of `INDEX_NEW`). Fix direction: `index.read(true)` before checking and before adding, or
  a fresh `Index::open`.
- Entries added to the cached index **stay in memory when `write()` fails** (e.g. `.git/index.lock` held). The next
  write on the same `GitLibrary` then writes them too: probed, a failed copy "first" followed by a successful copy
  "second" left `INDEX_NEW | WT_DELETED` entries for every path of "first". A retry of the same plan reports a false
  `Occupied`.
- Probe recipe: probe crate (see `wiki/pages/development/working-in-worktrees.md`), `GitLibrary::open`, compose,
  hold `.git/index.lock` with `fs::write`, store, remove the lock, store another plan, then read `statuses` with a
  fresh `Repository::open`. Sleep ~1 s before the other tool's index write so the racy-clean stamp check is not
  what saves you.
- Also probed fine: `repository.commit(Some("HEAD"), ..)` with a parent that is no longer the tip fails with
  "current tip is not the first parent"; unborn branch → `Failed`, nothing written; `core.autocrlf=true` → status
  clean after a CRLF fragment copy. Detached `HEAD`: the commit moves the detached `HEAD`, no branch.
- Round 2 (3f7a18b): fixed with `index.read(true)` before each check, stage and unstage, and after a failed
  `write()`. To prove a test reproduces the bug, `git archive <old> | tar -x` into `tmp-task/old`, drop in the new
  test file, run with its own `CARGO_TARGET_DIR`. A test of "staged path refuses the copy" must remove the file from
  disk after staging, or the working-tree check refuses it and the test passes on the buggy commit too.
