---
covers: [crates/core/src/history/**, crates/project-fs/**]
reviewed: 2026-10-12
---
# What a write refuses and how it rolls back

Detail of `write_all` (the port: `README.md`; the adapter as built: `../../../architecture/project-fs-adapter.md`).

- `WritePlan::new` already refuses what needs no file system: a path that is not canonical (`check_relative`:
  absolute, `..`, `\`), a path listed twice, a path that is both a file and a folder of another change, and paths
  that collide ignoring case.
- The adapter refuses, before its first write, **any path that passes through a symlink**, in the project or in
  `.ctxm/`, whether it leads outside or stays inside (`ProjectError::ThroughSymlink`; as
  `../../library/writes/writing-copies.md`:
  nothing is written through a symlink). The last component counts too: a managed file that is itself a symlink
  (`CLAUDE.md -> AGENTS.md`) is never read through or replaced, so the user's link survives. A link like
  `.ctxm -> .` or `docs -> .ctxm/base` would hide history writes among project files or overwrite a stored base.
- It also refuses a folder where a file goes (`NotAFile`) and two changes that resolve to one file (case-folding file
  systems).
- `executable: true` sets the executable bit; `executable: false` never removes an existing one (a local `chmod +x` is
  a local edit), so `read` still reports `executable: true` after a library change to plain. The one exception is a
  change built with `FileChange::restore_plain` (`clears_executable()` true): an unapply giving back an original that
  was not executable (TSK-040, ADR-016). `MemoryProject` and the file-system adapter (TSK-044) honour it: every
  execute bit goes, the other permission bits stay, and a rollback gives the bit back.
- A rollback decides "did this path exist before" with `symlink_metadata` (lstat), never `exists()`, which follows
  links: a dangling symlink looks missing, and removing what "we created" deletes the user's link. A rollback never
  removes a symlink (found in `library init`, TSK-027; probe: `../../../testing/probes/cli-binary-probes/README.md`).
- If a step fails and the restore fails too, the error is `RollbackFailed { path, message }` and names a file left
  changed ("could not write, and could not restore `p`, which is left changed: ..."); otherwise `Failed` ("could not
  write `p`, nothing was changed: ..."). A failed **read** is `ReadFailed` ("could not read `p`: ...") and never
  mentions writing: `status` and `diff` print it (TSK-033). A step that failed with its file still unchanged
  (a rename into place, or a `Remove` whose deletion failed after the backup was taken) drops its backup step, so the
  rollback never names it (TSK-032).
- `Remove` deletes the file, then the folders it empties inside `.ctxm/` only, `.ctxm` itself included (TSK-044:
  a full unapply leaves no empty `.ctxm/`); folders of the project stay, and so does a `.ctxm/` holding anything the
  plan did not remove.

Probe shapes: `../../../testing/probes/history/project-write-probes.md`,
`../../../testing/library-probes/library-path-probes.md`,
`../../../testing/method/probing-refusals.md`.
