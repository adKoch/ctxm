# Probing which file a failed rollback names (TSK-028 review, 2026-10-11)

- With hard-link backups, a step whose rename failed still has a `Restore` undo, but its target is the untouched
  original (same inode as the backup). When the rollback's renames fail too (`failing_from(n)`), that step reports
  `RollbackFailed` for a file that is NOT changed, and the newest-first order hides the file that really is.
- Probe: plan `a.md`, `sub/b.md`, rename failing from call 2 on. Result in round 1: `RollbackFailed { path:
  "sub/b.md" }`, `a.md` = new content, `sub/b.md` = old content, both backups left. Check the named path's content
  against the snapshot, not only the variant.
- `Path::new(".ctxm").ancestors()` ends with `""`, and `root.join("")` is the root: a climb of emptied folders that
  starts at a file named `.ctxm` reaches `remove_dir(root)` (it removed an empty project folder in a probe).
- Running a probe from a `git archive` copy inside the worktree: `nix develop` refuses the copy's untracked
  `flake.nix`; run `nix develop -c bash -c "cd <copy> && cargo test ..."` from the worktree root instead.
