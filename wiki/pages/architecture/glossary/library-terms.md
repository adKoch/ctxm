---
covers: []
reviewed: 2026-11-29
---
# Library terms

The terms for fragments, templates and the library, with where each is defined and their retired names.

- **fragment** — one stored unit: a file, a Markdown section or a directory such as a skill (REQ-001, ADR-003).
- **template** — an ordered composition of fragments and other templates, defined in `template.toml`, with a
  merge type and target path per fragment and variable defaults (ADR-003).
  Retired: "template" as the name of the templating engine's input (ADR-003: the word was overloaded).
- **target path** — where a fragment lands in a project; set by the template, not the fragment (ADR-003).
- **join** — making a new template from others, by link or by copy (REQ-001, ADR-003).
- **join by link** — the new template references its sources and follows their updates (ADR-003).
- **join by copy** — fragments are copied; the template records `forked-from = ["<template>@<commit>", ...]`, one per
  source, and never follows them (ADR-003).
- **diamond** — a source reached twice through links; included once (ADR-003).
- **lineage** — what a template inherits from: its direct links, the templates reached through them and the sources
  it was forked from, each ancestor told apart by kind (`direct`, `indirect`, `forked`); read, never stored
  (REQ-006 §2a). Not the ADR-003 term for joining.
- **flattened** — a template with everything resolved, in order; can be previewed (ADR-003).
- **merge type** — the named, format-specific way a fragment is combined with an existing target: `replace`,
  `skip-if-exists`, `append`, `prepend`, `append-unique`, `markdown-merge`, `markdown-replace`, `toml-merge`,
  `toml-override` (ADR-011); `json-merge` and `json-override` (ADR-020).
  Retired: *strategy*, `section-merge`, `key-merge` and the `<!-- ctxm:replace -->` marker (ADR-011);
  the code and the vectors use only merge types.
- **variables** — values rendered into opt-in fragments by MiniJinja (ADR-007, ADR-003); built-ins `project.name`,
  `project.path`.
- **section (library)** — a part of the library: `local/` (own content) and later `sub/<name>/` (ADR-005).
- **section (Markdown)** — a heading and its content; the unit of the Markdown handler (ADR-006).
- **subscription** — a read-only remote source mounted under `sub/<name>/`; later release (ADR-005).
- **pin** — what a project records for a template in its lock (ADR-005, REQ-010): a **version pin** (a version with the
  commit its release named) or a **commit pin** (a library commit id, never a tag; `version-terms.md`).
- **layer** — one template read at one pin: a version, a commit, or the library as opened (`LayerPin`, REQ-010 §2.4a).
  Not the project's **own layer** (`project-terms.md`), the project's own fragments on top of every template.
- **clash** — two layers of one template that write the same entry; the warning names the entry, both pins and a newer
  release that would remove it (REQ-010 d; `../../core/library/versions/two-versions/clash.md`).
- **library** — a git repository of plain files holding fragments and templates (ADR-005); read through `git2`
  (ADR-009).
- **own fragment** — a fragment stored under `local/fragments/<template name>/` for one template, written when the
  template is created or edited in ctxm (ADR-019 §1).
- **code mark** — the prominent marking of a file or change whose target can run code (a hook, `.mcp.json`, an
  executable, a script); shown in every diff and before a template save (ADR-008 §2, ADR-019 §4).
