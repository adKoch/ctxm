---
covers: []
reviewed: 2026-11-29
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
- **list of templates** — a project holds an ordered list of applied templates, flattened and planned as one whole;
  the lock keeps it in the order added (REQ-009 §2.1, ADR-022 §1, §3). Retired: "the project's template" (one only).
- **draft** — a setup made and previewed before it is applied: the list of templates, variables, library commit and
  the own layer's fragments, stored in `.ctxm/draft/`; writes nothing outside `.ctxm/` until `ctxm apply` (REQ-009
  §2.3-2.6, ADR-022 §4).
- **own layer** — the project's own fragments, on top of every template; managed after apply, marked `.` in the lock
(REQ-009 §2.5, §2a.8, ADR-022 §1). Not a **layer** (`library-terms.md`), which is a template read at one pin; the code
  uses "layer" for both (`OWN_LAYER`, `flatten_with_own`). Its rendered parts keep the templates' variable defaults in
  the lock's `[defaults]` (REQ-011 §3), so they survive an unapply of every template.
- **kept, no longer managed** — a file a dropped template wrote, which the owner edited or deleted: it stays as the
  owner
  left it and leaves the lock (REQ-009 §6.2, same rule as `ctxm unapply --template`; TSK-171). Not the same as
  **held**, which stays in the lock until settled.
- **line marks** — which template, or the own layer, each line of a planned file comes from (REQ-009 §2a.3, ADR-022
  §5).
- **registry** — the library's list of project paths per template, for `update --all` (ADR-004).
- **dry run** — `--dry-run`: show what update would do without writing (ADR-004).
- **proposal** — a conflict resolution made in the hosted web UI, applied only by the CLI after review (ADR-008).
- **code-running change** — a change to hooks, permissions, MCP servers, executables, `.envrc` or scripts (ADR-008).
