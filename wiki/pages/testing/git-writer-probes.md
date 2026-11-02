---
covers: [crates/library-git/src/write.rs, crates/library-git/src/write/**, crates/library-git/src/workdir.rs, crates/library-git/src/placement.rs]
reviewed: 2026-11-02
---
# Git writer probes

Re-probe on any change to `LibraryWriter` on `GitLibrary`: `store_copy` (`../core/library/writes/writing-copies.md`),
`store_description` (last section) and `store_template` (its probes:
`../core/library/writes/storing-authored-templates.md`,
Tests). Setup and probe crate: `git-adapter-probes.md`. A change to a shared helper (`placement()`,
`make_executable`, `holds_committed`) re-probes every write.

Build the states with `git2` and a temp dir, then compare `HEAD`, `statuses` (untracked included) and a
listing of the working tree before and after a refused copy.
- Paths already used: untracked file, staged file, file where a folder is needed, symlink (also dangling, also
  pointing outside) at a folder on the way, a template committed after the pin was taken.
- The user's own changes at other paths: edited tracked file, untracked folder, staged new file; all must survive
  with the same status lines.
- Modes (TSK-025): build the source tree with the tree builder (100755 entries; `tests/modes.rs` has a helper that
  turns a list of path, mode, content into nested trees) and check the new commit's modes with `tree.get_path`, the
  disk by execute bits only (`mode & 0o111`: none on plain files, one per read bit on executables). The other bits
  come from the umask, so an exact `0o644` or `0o755` fails at umask 002 or 077: run the tests under `umask 022`,
  `002` and `077`. Also check `status` clean. The on-disk test compares each executable with a plain sibling
  (`mode(exe) == mode(plain) | (mode(plain) & 0o444) >> 2`), so a forced `0o755` fails at umask 077 (TSK-029 proved it
  by mutation). The `scripts/*.sh` re-enter the dev shell, whose profile resets the umask: set it inside, with
  `nix develop <worktree> --command <script that runs umask 077 and cargo test>`.
- A plan the core did not compose: `../..`, an empty or absolute path, backslashes.
- A bare repository (`RepoBuilder::new().bare(true).clone(local_path, dir)` works without `git`): commit only.
- No `user.name` in any config: the committer falls back to `ctxm <ctxm@localhost>`.
- **Cached index** (`Repository::index()` is loaded once and never re-read by itself; TSK-022 rounds 1-2, fixed with
  `index.read(true)` before each check, stage and unstage, and after a failed `write()`): probe that a path another
  handle staged since the first load stays staged after a copy, and that entries of a copy whose `write()` failed
  (`.git/index.lock` held; `fs::write` the lock, store, remove it, store another plan) do not appear in the next one
  (no false `Occupied`). Sleep about 1 s before the other handle writes, so the racy-clean check is not what saves
  you. Test the "staged path refuses" case with the file removed from disk, or the working-tree check refuses it first
  and the test passes on the buggy commit.
- Also probed: a parent that is no longer the tip fails ("current tip is not the first parent"); an unborn branch is
  `Failed` with nothing written; `core.autocrlf=true` leaves status clean after a CRLF fragment copy. Detached `HEAD`
  is refused (`DetachedHead`).
- Not probed: filters other than autocrlf (the blob in the commit is the raw bytes; the file on disk is raw too),
  case-insensitive filesystems, a concurrent writer.

## Saving a description
Tests: `crates/library-git/src/tests/describe.rs`. Each refusal leaves `HEAD`, `status` and the file unchanged.
- `Stale`: a commit since `read_at`.
- `Unsaved`, the change kept: `template.toml` edited, staged (disk reverted too), or replaced by a symlink.
- `UnknownTemplate`: a missing or non-canonical name, a committed symlink as `template.toml` or its folder (TSK-076).
- No commit for the same description; a bare repository gets the commit only.
- Probed with a scratch probe crate (`git-adapter-probes.md`; TSK-070): a held `.git/index.lock`, another handle
  staging, detached
  `HEAD`, an executable `template.toml`, `core.autocrlf=true`.
