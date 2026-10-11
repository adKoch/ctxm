---
id: ADR-003
title: Library model — fragments, templates in template.toml, join by link or copy, strategy and target per fragment
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
superseded_in_part_by: ADR-011 (decision 4, strategies → merge types)
---
## Context
The owner wants stored files to be combinable in a chosen order, appended, overwritten or omitted, and templates that
can be joined into new templates by link or by copy. "Template" was overloaded (composition vs. engine template).

## Decision
1. **Terms:** a **fragment** is one stored file, Markdown section or directory; a **template** is an ordered
   composition of fragments and other templates; **variables** are the values the templating engine fills in.
2. A template is a folder with a **`template.toml`**: its fragments in order, each with a target path and a strategy;
   its joined templates (`link` or `copy`); its variable defaults.
3. **The template sets the target path**, not the fragment; a fragment may suggest a default path. One fragment can
   land in `CLAUDE.md` in one template and in `docs/testing.md` in another.
4. **Strategies:** `append`, `prepend`, `replace`, `skip-if-exists`, `section-merge` (Markdown), `key-merge` (TOML).
   When the target exists and no strategy is set: Markdown → `section-merge`, TOML → `key-merge`, anything else →
   skip and warn. Nothing is overwritten silently.
5. **Join by link:** the new template references its sources and follows their updates. Cycles are rejected; a
   source reached twice (a "diamond") is included once; the new template's own entries override linked ones.
6. **Join by copy:** fragments are copied into the new template, which records `forked-from: <template>@<commit>` and
   never follows the source.
7. The **flattened** result of a template (everything resolved, in order) can be previewed before applying.

## Consequences
- Linked templates make one edit reach many projects; the preview is essential to understand long chains.
- Sharing between related projects (the game and its art project) goes through a shared template, never
  project-to-project links: data flows only library → projects.

## Owner's words
- "join templates to make them create a new template either as links, so that we can easily update or by copy so
  that we can quickly compose a new one" (2026-10-11)
- "We probably would have a template for those 2 and we could update this template and run another command to pull
  those changes to each project" (2026-10-10)
