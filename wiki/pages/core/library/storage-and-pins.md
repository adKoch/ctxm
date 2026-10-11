---
covers: [crates/core/**]
reviewed: 2026-10-11
---
# Storage, sections, pins

Approved design (ADR-005); planned. Release 0.1 needs only the local library.

- The library on each machine is a git repository of plain files; history, diff and backup come from git.
  The adapter reads it with `git2` (vendored libgit2), so no `git` install is needed (ADR-009).
- Sections: `local/` (editable) and, later, `sub/<name>/` (subscriptions).
- A **pin** is `(source, commit)`; projects record pins in `.ctxm/ctxm.lock`.
- **Rule (ADR-005):** every operation works offline against the local library.
- **Rule (ADR-005):** a project changes only through explicit operations such as `update`.
- **Rule (REQ-001, P3):** edits stay local; nothing flows back to the library automatically.

## Later
- Hosted server: git remote plus UI and API; two conflicting offline machines get a rejected push, then pull and
  merge in the merge UI (ADR-005).
- Subscriptions are read-only remotes under `sub/<name>/`; sync is fetch.
- **Rule (ADR-005):** subscribed content is changed only by copying it into `local/` (join by copy).
- **Rule (ADR-005):** credentials live in the OS keyring or environment variables, never in the library or in
  `.ctxm/`.
