---
covers: [crates/core/**, crates/library-git/**, crates/project-fs/**]
reviewed: 2026-11-27
---
# Ports and adapters

The core talks to the outside world through ports (ADR-002): the two below, and the writers beside the library one.

| Port | Gives the core |
|---|---|
| `LibraryStore` | The library: fragments, templates, their commits, the registry |
| `ReleaseStore`, `ReleaseWriter` | A template's releases and the library as it was at one; storing a release (`../core/library/versions/port/README.md`) |
| `ProjectFiles` | A project's files and its `.ctxm/` folder |

## Adapters
- Local git library: a git repository of plain files on this machine (ADR-005), read and written through `git2`
  with vendored libgit2 (ADR-009).
- Remote HTTP library (later): the same `LibraryStore` behind a hosted server.

Local and hosted modes differ only in the adapter behind the same core (ADR-002).

## What this means for code
- The port traits live with the core; adapters implement them.
- Core logic (merge types, handlers, rendering, merges, history) is tested with in-memory or temporary-directory
  implementations of the ports, not with git or a network.
- **Rule (ADR-002):** the core knows no adapters.
- **Rule (ADR-009):** the git adapter uses the `git2` library, never the `git` binary; 3-way merging stays in the
  core.
- **Rule (ADR-004):** a failed apply or update leaves the project as it was (write to temporary files, then move
  into place); the `ProjectFiles` adapter must make this possible.

`LibraryStore` so far (`crates/core/src/library/store.rs`) is read-only: `read_template(name)` returns the text of
`template.toml` or `None`, `fragment_exists(path)` answers whether a fragment (file or directory) is there,
`read_fragment(path)` returns a file's bytes or `None`, `is_executable(path)` whether that file is executable (the
only mode the port knows, as a `bool`, never git mode numbers: ADR-002; TSK-025), `list_fragment_files(dir)` the
files below a directory fragment, and `list_templates()` returns the sorted template names.
Commits and the registry are not on the port yet: the commit is chosen when the adapter is opened. Its in-memory test
implementation lives with the tests (`library/tests/memory_store.rs`), never in product code.

`LibraryWriter` (`library/writer.rs`, TSK-022) is the write port beside it, with three writes. Each is one change
that returns its commit id, or fails with `WriteError` and changes nothing:
- `store_copy(&CopyPlan)` stores a new template and its fragments; composing the plan is pure core work
  (`compose_copy`). Details: `../core/library/writes/writing-copies.md`.
- `store_description(template, read_at, description)` (TSK-070) changes the description in an existing local
  template's `template.toml`; the new text is the core's (`Manifest::replace_description`). Details:
  `../core/library/writes/editing-descriptions.md`.
- `store_template(&AuthorPlan, read_at)` (TSK-081) stores a template written in ctxm; its default answers
  `Failed` where an adapter does not implement it. The plan: `../core/library/writes/authoring.md`; the git library's
  commit
  (TSK-082): `../core/library/writes/storing-authored-templates.md`.

`GitLibrary` implements all of them: `LibraryStore`, `LibraryWriter`, `ReleaseStore` and `ReleaseWriter` (REQ-010). A core function that reads a library is given a `Library` (`library/handle.rs`): the `&dyn LibraryStore` and the `&dyn ReleaseStore` of one adapter together (`../core/library/versions/port/extending/core-code.md`).

The git adapter is `GitLibrary` in `crates/library-git` (package `ctxm-library-git`, TSK-012): see
`../core/library/git-library-adapter.md` for its layout, pinning and symlink rule.
`ProjectFiles` (`crates/core/src/history/port.rs`, TSK-013; `../core/history/project-files/README.md`) has two methods:
`read(&self, path) -> Result<Option<ProjectFile>, ProjectError>` (`ProjectFile { bytes, executable }`) and
`write_all(&mut self, &WritePlan) -> Result<(), ProjectError>`, all or nothing. A `WritePlan` is a list of
`FileChange { path, action: Write { bytes, executable } | Remove }` (plus `clears_executable()`, TSK-040), already
checked for canonical paths, duplicates and file/folder overlap. Paths are project-relative; the lock and stored
copies are plain files under `.ctxm/`. The
file system adapter is `ProjectDir` in `crates/project-fs` (package `ctxm-project-fs`, TSK-028): it refuses any path
through a symlink, a symlinked file included, and does the rollback (`RollbackFailed` if that fails). Its in-memory
test implementation is `history/tests/memory_files.rs`.

See `workspace.md`, `../core/library/README.md`, `../core/history/README.md`.
