---
id: REQ-001
title: ctxm MVP — a local library of combinable project files, applied with format-aware merging
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-10-11 — "approved, go ahead")
release: 0.1
---

# REQ-001 — ctxm MVP

Source: design discussion with the owner on 2026-10-10 and 2026-10-11 (`ASSUMPTIONS.md`, rounds 1–6).
Items marked **[DECIDED]** are the owner's answers, quoted. Items marked **[PROPOSED]** are the Leader's proposals
the owner agreed to in discussion ("All of that sounds good", 2026-10-11) and approves with this record.

## 1. Problem and vision
- [DECIDED] "I am creating a lot of projects with a lot of pocs and related sideprojects like a game and a
  sideproject with art design for it. There is potentially a lot of claude/agent, methodology, organizational
  assumption." Today this context is copied between projects by hand (`~/projects/ai-directives`), and copies drift.
- [DECIDED] "a dedicated storage app with gui and cli that allows to store claude code project structure files and
  more. These would be combinable where you can also choose combine order and content gets appended in that order,
  or by setting completely overwritten or omitted if exists."
- [DECIDED] "Any files. I think it would mostly be operating on .md files, but it could also be something like .toml
  configs or .properties or .ini." `ctxm` is a general library of combinable files; Claude Code is the main use.

## 2. Principles
- P1 **Never lose the user's work.** Nothing in a project is overwritten silently; conflicts are reported; the
  original is recoverable (ADR-004).
- P2 **Local-first and offline.** [DECIDED] "it must be able to work offline" (ADR-005).
- P3 **Edits stay local.** [DECIDED] "Edits in the project should be local." Nothing flows back to the library
  automatically.
- P4 **Pinned, explicit updates.** [DECIDED] "commit pinning should be fine"; changes arrive only through operations
  such as `update` (ADR-005).
- P5 **Review before anything that can run code is written** (ADR-008).
- P6 **Reproducible.** Every step works through `nix develop` plus a script or doc (ADR-001).

## 3. Concepts (ADR-003)
- **Fragment** — one stored unit: a file, a Markdown section, or a directory (e.g. a skill).
- **Template** — an ordered composition of fragments and other templates, with a strategy and a target path per
  fragment, and variable defaults. Defined in `template.toml`.
- **Join** — [DECIDED] "join templates to make them create a new template either as links, so that we can easily
  update or by copy so that we can quickly compose a new one."
- **Strategy** — what happens when the target exists: `append`, `prepend`, `replace`, `skip-if-exists`,
  `section-merge` (Markdown), `key-merge` (TOML).
- **Variables** — values rendered into opt-in fragments by MiniJinja (ADR-007).
- **History** — per managed file: `base` (before the first apply), `rendered` (last apply output), `current` (on
  disk) (ADR-004).

## 4. Scope of release 0.1 [DECIDED: "yes" to MVP-first, 2026-10-11]
1. A local git-backed library (`local/` section) holding fragments and templates.
2. Templates joined by link and by copy; the flattened result can be previewed.
3. Format handlers: Markdown (heading sections), TOML (keys, comments kept), plain text, whole file (ADR-006).
4. MiniJinja rendering of opt-in fragments, render first then merge (ADR-007).
5. Per-project history in `.ctxm/`; committing or ignoring it is the user's choice.
6. CLI: `apply`, `status`, `diff`, `update` (`--dry-run`, `--all <template>`), `resolve`, `unapply`.
7. A registry of which projects use which template, so `update --all` reaches them; missing projects are flagged.
8. A local server with a Svelte + CodeMirror web UI: browse, compose, preview, status/diff, merge and resolve.
9. Review step with prominent marking of changes that can run code (hooks, MCP servers, executables, `.envrc`).

## 5. Later releases (not 0.1)
- Hosted server with authentication and per-machine tokens; push/pull sync; server-proposed resolutions applied by the
  CLI after review. [DECIDED] "server proposes is fine".
- Subscriptions: [DECIDED] "our library has sections of local or some subscribed sources, so that we can point to
  given url with credentials and sync with remote".
- INI, properties, JSON, YAML handlers; `promote` (local edit → library fragment).

## 6. Acceptance of 0.1 (outline; the release plan details it)
- Applying a template of 3 fragments to a project with an existing `CLAUDE.md` merges by section and records history.
- After a local edit and a template change, `update` keeps the edit and brings the change, or reports a conflict.
- `update --all` on a template updates every registered project and stops on conflicts.
- `unapply` restores the original files.
- The web UI shows the same status and resolves a conflict that the CLI then sees as resolved.
