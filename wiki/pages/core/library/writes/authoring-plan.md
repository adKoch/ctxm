---
covers: [crates/core/src/library/author/**]
reviewed: 2026-11-05
---
# The authoring plan

The `AuthorPlan` that `plan_new_template` and `plan_template_edit` return: the manifest, the writes, the removals and
the code marks (the input and the refusals: `authoring.md`).

## Fields
`AuthorPlan { template, kind: New | Edit, manifest, manifest_changed, writes, removals, entries, message }`.
- `manifest`: the new `template.toml`. An edit changes it with `toml_edit` only where the description,
  `forked-from`, variables or entries differ. An entry that stays keeps its table, comments included, matched by
  its parsed item. The text must parse back to exactly the wanted manifest, else it is written afresh (comments
  lost, meaning kept). `forked-from` stays; the description is written as its own save writes it
  (`editing-descriptions.md`). An unchanged edit gives the stored text byte for byte: `changes_nothing()`.
- `manifest_changed`: always for `New`, even empty (`""`); for an edit, when the text differs.
- `writes`: written fragments whose bytes or mode differ (`NewFragment`, path below `local/fragments/`).
- `removals`: files of dropped fragments **under `<name>/` only** that no entry and no other template uses
  (directly or through a directory fragment), file by file. A template whose `template.toml` cannot be read keeps
  a file when its text contains the file's path or one of its folders below `<name>` (which every link names).
  Gap: one using the whole `<name>` folder does not keep it.
- `entries`: each `Item` with `risks: Vec<CodeRisk>` from `apply::risks_of(target, content, executable)`, as an apply
  marks it (ADR-008 §2, `../../history/plans/apply/README.md`), read over the `PlannedStore`: a kept directory fragment
  is marked per file below its target, written files included. `code_running_entries()` counts marked ones.
- `message`: `Create template <name>` or `Change template <name>`.


Tests: `crates/core/src/library/tests/author*.rs`.
