---
covers: []
reviewed: 2026-11-02
---
# Project terms

The terms for a project's history and its `.ctxm/` folder, with where each is defined.

- **history** — per managed file: base, rendered and current (REQ-001, ADR-004).
- **base** — the file before the first apply; may be absent (ADR-004).
- **rendered** — the output of the last apply, stored in `.ctxm/` (ADR-004).
- **current** — the file on disk (ADR-004).
- **local edits** — `diff(rendered, current)`; they stay in the project (ADR-004).
- **.ctxm/** — the per-project folder with the lock and stored copies (ADR-004).
- **ctxm.lock** — applied templates with pins, variable values and managed files (ADR-004).
- **managed file** — a project file written by an applied template (ADR-004).
- **update** — re-render from the new pin, then 3-way merge (ADR-004).
- **3-way merge** — rendered as base, current as ours, new render as theirs; line-based text merge is `diffy` in
  the core, not `git merge-file` (ADR-004, ADR-009).
- **single binary** — `ctxm` runs with no `git`, libgit2 or other tool installed; libgit2 is compiled in (ADR-009).
- **resolve** — marks conflicts as done (ADR-004).
- **unapply** — restores base, keeping cleanly merging local edits (ADR-004); a file it cannot restore cleanly is
  **held**, with its stored copies, until settled; `--take-original` gives back the base and drops the edits (REQ-001
  §6, TSK-036).
- **registry** — the library's list of project paths per template, for `update --all` (ADR-004).
- **dry run** — `--dry-run`: show what update would do without writing (ADR-004).
- **proposal** — a conflict resolution made in the hosted web UI, applied only by the CLI after review (ADR-008).
- **code-running change** — a change to hooks, permissions, MCP servers, executables, `.envrc` or scripts (ADR-008).
