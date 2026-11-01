---
id: REQ-004
title: Create and edit templates from scratch, unsaved-draft warning, wiki page rule
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-11-01 — "approved", confirmed as "Both")
release: 0.4
---

# REQ-004: Create and edit templates from scratch

Source: the owner on 2026-11-01, trying 0.3: "is it possible to create a template without any source templates to
create a base template or am I using this process wrong?" Then: "yes, write it up for 0.4".

## 1. Problem
Compose can only join templates that already exist; it refuses an empty source list. Nothing in ctxm creates a base
template, meaning one with its own fragment files. Today such a template is written by hand in the library's git
repository: a `local/templates/<name>/template.toml`, files under `local/fragments/`, and a commit. That is how
`leader`, `worker-reviewer` and `leader-team` were made.

## 2. Decisions [DECIDED, owner, 2026-11-01, choices as offered]
1. **Where:** "Web UI and CLI (Recommended)": "A "New template" action in the web UI, and `ctxm template new` for
   scripts and terminals. Both store one library commit the same way."
2. **Content of the files:** "Write in an editor": "Type or paste each file's content in the UI's editor (with
   Markdown Preview for .md)." Not chosen: importing files from a project, and reusing another template's fragments.
3. **Editing later:** "Yes, edit later too (Recommended)": "The same screen edits an existing local template; each
   save is one library commit, refused when stale, as descriptions are now."
4. **From the 0.3 leftovers:**
   - "Unsaved-draft warning": "Warn before leaving Compose or a description editor with unsaved changes."
   - "Wiki rule proposal": "Adopt the librarian's rule: one-sentence page summaries; split a page at the word limit
     before trimming facts." This is a rule change, so the librarian writes it into `wiki/guidelines.md`.
   - Not chosen for 0.4: screen-reader pick-up of a Compose source by click.

## 3. Further decisions [DECIDED, owner, 2026-11-01, choices as offered]
1. **CLI shape:** "Add from a file path": "Also `ctxm template add <name> <file> --target … --merge-type …`, reading a
   local file's content (a CLI form of import)." So the CLI has `ctxm template new <name> [--description …]` and
   `ctxm template add`.
2. **Variables on screen:** "Set a template's variables and their defaults in the template editor (today only by
   hand in template.toml)." Not chosen: deleting a whole template.
3. **Where new fragment files live** (Leader's proposal, the owner may change it): under
   `local/fragments/<template name>/`, as copied fragments already are, so names never collide.

## 4. Constraints [PROPOSED]
- REQ-002 §3 and REQ-003 §3 stay: CSP with a nonce, the token, local only, hostile names and content shown safely,
  keyboard use, 400 px with no sideways page scroll.
- Every write is one library commit. It is refused when the library changed since the page read it, and it keeps
  any uncommitted user work, as the description save does (TSK-070).
- A new or changed file that can run code (ADR-008, "CAN RUN CODE") is marked as such in the UI before it is saved.
- Targets go through the same path rules as today (ADR-015). A target inside `.git` is refused.
- Templates made by hand, by 0.2 and by 0.3 stay readable and editable. The CLI keeps its current commands.

## 5. Acceptance [PROPOSED]
- In the web UI, I can create a template with a name and a description and no sources. I add files, giving each a
  path, a target, a merge type and `render`, and write their content in an editor, with Markdown Preview for `.md`
  files. The template is then stored as one library commit, and `ctxm templates`, `ctxm show` and `ctxm apply` work
  with it.
- I can open a local template and add, remove or change its files, targets, merge types and content. Each save is
  one commit. A stale save is refused and my changes are kept.
- `ctxm template new <name>` creates a template, and `ctxm template add <name> <file> --target … --merge-type …`
  adds a file to it from a local path. Each is one library commit, and the web UI and the other commands see the
  result.
- The template editor sets variables and their defaults.
- Leaving Compose, a description editor or the template editor with unsaved changes asks before the changes are
  dropped.
- Wiki pages open with a one-sentence summary. A page at the word limit is split before any fact is trimmed.
- Hostile names and content stay safe. The tests and browser checks of 0.3 still pass.
