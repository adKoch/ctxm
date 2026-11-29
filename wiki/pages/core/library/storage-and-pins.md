---
covers: [crates/core/**, crates/library-git/**]
reviewed: 2026-11-29
---
# Storage, sections, pins

Approved design (ADR-005). The local library and its git adapter are built; subscriptions are planned.

- The library on each machine is a git repository of plain files; history, diff and backup come from git.
  The adapter reads it with `git2` (vendored libgit2), so no `git` install is needed (ADR-009).
- Sections: `local/` (editable) and, later, `sub/<name>/` (subscriptions).
- A **pin** is what a project records per template in `.ctxm/ctxm.lock`: a version with the commit its release named, or
  a
  commit (`TemplatePin`, `../history/version-pins/README.md`).
- Versions (REQ-010) sit beside the pin: releases are git tags `<template>@<version>`, listed and written through the
  versions port (`versions/port/README.md`, on git `versions/port/git-adapter.md`). A commit pin names a commit id and
  nothing else: a tag is refused as one, a release's own included. A version is read by finding its release and
  opening the commit it names, never by following a tag as a pin.
- **Rule (ADR-005):** every operation works offline against the local library.
- **Rule (ADR-005):** a project changes only through explicit operations such as `update`.
- **Rule (REQ-001, P3):** edits stay local; nothing flows back to the library automatically.

The git adapter, its pinned opening, its layout and its refusals: `git-library-adapter.md`.

## Later
- Hosted server: git remote plus UI and API; two conflicting offline machines get a rejected push, then pull and
  merge in the merge UI (ADR-005).
- Subscriptions are read-only remotes under `sub/<name>/`; sync is fetch.
- **Rule (ADR-005):** subscribed content is changed only by copying it into `local/` (join by copy).
- **Rule (ADR-005):** credentials live in the OS keyring or environment variables, never in the library or in
  `.ctxm/`.
