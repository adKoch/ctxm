---
covers: [crates/core/**, crates/library-git/**]
reviewed: 2026-10-11
---
# Storage, sections, pins

Approved design (ADR-005). The local library and its git adapter are built; subscriptions are planned.

- The library on each machine is a git repository of plain files; history, diff and backup come from git.
  The adapter reads it with `git2` (vendored libgit2), so no `git` install is needed (ADR-009).
- Sections: `local/` (editable) and, later, `sub/<name>/` (subscriptions).
- A **pin** is `(source, commit)`; projects record pins in `.ctxm/ctxm.lock`.
- **Rule (ADR-005):** every operation works offline against the local library.
- **Rule (ADR-005):** a project changes only through explicit operations such as `update`.
- **Rule (REQ-001, P3):** edits stay local; nothing flows back to the library automatically.

## The git adapter (TSK-012, `crates/library-git`)
- `GitLibrary::open(path)` pins `HEAD`; `open_at(path, commit)` pins a commit id of 4 to 40 hex digits and nothing
  else: a branch, tag or `HEAD~1` is refused (`NotACommitId`), so a pin cannot move or be shadowed by a branch named
  like a short id. An ambiguous prefix is `AmbiguousCommit`, an absent one `UnknownCommit`. Errors print the path
  and commit escaped, read nothing, and name them. `commit()` returns the pinned id for a lock file.
- It reads committed content only (the commit's tree): uncommitted and untracked files never show.
- Layout: `local/templates/<name>/template.toml` and `local/fragments/<path>`. A template name may be nested
  (`group/inner`); `list_templates` returns every folder under `local/templates` holding a `template.toml`, sorted,
  skipping names `check_relative` refuses (they could not be flattened and could forge terminal output).
  `fragment_exists` answers from the tree entry without loading the object.
- Symlinks are never followed. A symlink as a template file or fragment is a `StoreError`; one in the middle of a path
  leads nowhere (the path is missing); a symlinked `template.toml` is not listed.
- The executable bit is read from the tree entry (mode 100755; `LibraryStore::is_executable`, TSK-025); every
  other blob mode counts as not executable. Symlinks and submodules inside a directory fragment still refuse the copy.
- `git2` uses `vendored-libgit2` with default features off (no HTTPS/SSH); `libz-sys` has its `static` feature on,
  so zlib is always linked statically. Tests build repositories with `git2` in temp dirs and pass with `git` absent
  from `PATH` (`docs/setup.md`).
- `idna_adapter` is pinned to `~1.1` in `[workspace.dependencies]` (ADR-013) and named by `ctxm-library-git` so the
  pin takes effect. It drops the ICU4X chain: the adapter adds 23 `+name` lines to `Cargo.lock` against main, not 39.
  1.1 keeps full non-ASCII hostname (UTS 46) handling through smaller unicode-rs crates; `=1.0.0` would be
  ASCII-only. No hostname is processed offline anyway. Lift the pin when `url` needs 1.2.
- Licenses: `libgit2-sys` says "MIT OR Apache-2.0" in Cargo metadata, but the vendored C is GPLv2 with a linking
  exception, plus xdiff (LGPL-2.1+), PCRE2 (BSD), zlib, sha1dc and llhttp (MIT). Cargo license tools do not see this.
- Probes for the adapter: `../../testing/git-adapter-probes.md`.
- Writing a copy (TSK-022) is `LibraryWriter` on `GitLibrary`: one commit on the checked-out branch, new files also in
  the working tree and index, nothing else touched (`writing-copies.md`). Remotes and `sub/<name>/` come later: the
  section
  joins template identity then.

- Creating a library (TSK-027) is `GitLibrary::create(path)`: the location must be missing or an empty folder
  (otherwise `CreateError::Occupied`, nothing changed); it makes the `local/templates` and `local/fragments` folders
  with a `.gitkeep` each and one commit, and opens the result. A failure removes what the call created.
  `identity.rs` holds the committer fallback shared with `store_copy`.

## Later
- Hosted server: git remote plus UI and API; two conflicting offline machines get a rejected push, then pull and
  merge in the merge UI (ADR-005).
- Subscriptions are read-only remotes under `sub/<name>/`; sync is fetch.
- **Rule (ADR-005):** subscribed content is changed only by copying it into `local/` (join by copy).
- **Rule (ADR-005):** credentials live in the OS keyring or environment variables, never in the library or in
  `.ctxm/`.
