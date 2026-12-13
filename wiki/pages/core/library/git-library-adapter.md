---
covers: [crates/library-git/**]
reviewed: 2026-12-13
---
# The git adapter of the library

How `GitLibrary` (`crates/library-git`, TSK-012) reads and writes the library as a git repository, and how it opens a
pinned commit (ADR-005, ADR-009; pins: `storage-and-pins.md`).

- `GitLibrary::open(path)` pins `HEAD`; `open_at(path, commit)` pins a commit id of 4 to 40 hex digits and nothing else:
  a branch, tag or `HEAD~1` is refused (`NotACommitId`), so a pin cannot move or be shadowed by a branch named like a
  short id. The id of anything but a commit (an annotated tag's too) is `UnknownCommit`. An abbreviation is
  `AmbiguousCommit` only when it fits several commits (counted by commits, as `open_commit` counts); an absent one is
  `UnknownCommit`. The adapter's errors print the path and commit escaped, read nothing, and name them;
  `unapply --template` words a refused lock pin in the core's words, naming the template and no path
  (`versions/port/commit-pins.md`). `commit()` returns the pinned id for a lock file.
- It reads committed content only (the commit's tree): uncommitted and untracked files never show.
- Layout: `local/templates/<name>/template.toml`, `local/fragments/<path>`, and `local/presets/<name>.toml`. A
  template name may be nested (`group/inner`); `list_templates` returns every folder under `local/templates` holding
  a `template.toml`, sorted, skipping names `check_relative` refuses (they could not be flattened and could forge
  terminal output). `list_presets` returns the sorted stems of regular `.toml` blobs directly under `local/presets/`
  matching `check_preset_name`; `read_preset` reads committed UTF-8 text at the pinned commit (`LibraryAt`).
  `fragment_exists` answers from the tree entry without loading the object.
- Symlinks are never followed. A symlink as a template file, fragment, preset file, or `local/presets` directory is
  a `StoreError`; one in the middle of a path leads nowhere (the path is missing); a symlinked `template.toml` or
  preset `.toml` is not listed.
- The executable bit is read from the tree entry (mode 100755; `LibraryStore::is_executable`, TSK-025); every
  other blob mode counts as not executable. Symlinks and submodules inside a directory fragment still refuse the copy.
- Tests build repositories with `git2` in temp dirs and pass with `git` absent from `PATH` (`docs/setup.md`).
- `git2`'s features, the `idna_adapter` pin and the licenses of the vendored C: `git-dependencies.md`.
- Probes for the adapter: `../../testing/library-probes/git-adapter-probes.md`.
- Writing a copy (TSK-022) is `LibraryWriter` on `GitLibrary`: one commit on the checked-out branch, new files also in
  the working tree and index, nothing else touched (`writes/writing-copies.md`). Changing a description (TSK-070) is
  one commit too, refused when the library moved on since it was read (`writes/editing-descriptions.md`). Remotes and
  `sub/<name>/` come later: the section joins template identity then, and subscribed templates become read-only.
- `GitLibrary::create(path)` (TSK-027) makes a new library: details in `../../cli/library-commands/README.md`.

