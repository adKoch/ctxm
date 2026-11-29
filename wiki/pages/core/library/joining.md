---
covers: [crates/core/src/library/**]
reviewed: 2026-11-16
---
# Joining templates

Approved design (ADR-003). Join by link and the flattened preview are built (TSK-010; details and the position of
overridden entries in `templates/flattening.md`); join by copy is built (TSK-022); composing a new template by link is
built (TSK-046); composing that follows some sources and copies others is built (TSK-069, ADR-017:
`following-and-copying.md`). Joining makes a new template from others.

## By link
The new template references its sources and follows their updates.
- **Rule (ADR-003):** cycles are rejected.
- **Rule (ADR-003):** a source reached twice (a diamond) is included once.
- **Rule (ADR-003):** the new template's own entries override linked ones.
- **Composing (TSK-046):** `compose_link(store, &LinkRequest { name, sources })` gives a `CopyPlan` with no
  fragments, a `template.toml` of one `link` entry per source in order, and the message `Link <sources> into
  template <name>`. It refuses what `compose_copy` refuses (same `CopyError`s, same checks) by flattening the new
  template over the store first, which also catches a source linking back to the new name (a cycle).
  `LibraryWriter::store_copy` stores it as one commit like a copy.

## By copy
The new template owns copies of its sources' fragments and never follows the sources (ADR-003).
- **Rule (ADR-003):** the copy records where it came from in `forked-from` and is never updated from it.
- **`forked-from`:** an array of `"<template>@<commit>"` in `[template]`, one per source in copy order, at the pinned
  commit. Empty (`Manifest::forked_from`) when not made by copy. Flattening ignores it; the lineage lists it
  (`lineage.md`).
- **Content:** `compose_copy(store, &CopyRequest { name, sources, commit })` flattens a virtual template that
  links the sources in order, so the copy has exactly the entries (order, targets, merge types, `render`) and merged
  variables that linking them gave; the new `template.toml` has no `link`. A source named twice, no source, a
  taken or non-canonical name, a missing or broken source are `CopyError`s; nothing is composed.
- **Fragments:** a copied fragment lives at `<new template name>/<source fragment path>` in the fragments folder,
  so names cannot collide with the originals and two copies never share a file. A directory fragment (a skill) is
  copied file by file (`LibraryStore::list_fragment_files`). Composing refuses a destination that the pinned library
  already uses or that has a file on the way. A file reached twice (directory and file in it) is copied once.
- **Mode:** a copied file keeps its executable bit (`NewFragment::executable`, read with
  `LibraryStore::is_executable`); other permission bits are not carried.
- **Name (TSK-047):** both joins check the new name with `check_template_name` (`paths.rs`, shared with authoring
  since TSK-089), which is `check_storable`: the canonical form (`check_relative`)
  and no `.git` segment in any case (`.git`, `a/.GIT/b`), which git refuses to store, so it is an `InvalidName`
  (`PathProblem::GitFolder`, the API's `400 invalid-name`) before anything is written, not a write failure. Targets
  keep `check_relative` only: a `.git` target is a code mark (`git-folder`).
- **Result:** a `CopyPlan` (name, `template.toml` text, `NewFragment`s, commit message). The core writes nothing;
  `LibraryWriter::store_copy(&plan)` does; how the git library writes it: `writes/writing-copies.md`.

## Flattened preview
- **Rule (ADR-003):** the flattened result of a template (everything resolved, in order) can be previewed before
  applying. It is essential for long link chains.

## Sharing between projects
Related projects (for example a game and its art project) share through a shared template, never project-to-project
links.
- **Rule (ADR-003):** data flows only library to projects.

Variable precedence across joined templates: `../rendering/README.md`.
