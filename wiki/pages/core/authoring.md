---
covers: [crates/core/src/library/author/**, crates/core/src/library/writer.rs]
reviewed: 2026-11-02
---
# Authoring a template

The core plans a template written in ctxm, new or an edit of a local one, as one checked `AuthorPlan` that a
`LibraryWriter` stores as one change (TSK-081; REQ-004, ADR-019). It sits here because `library/` is full.

## Input
`plan_new_template(store, &AuthorRequest)` and `plan_template_edit(store, &AuthorRequest)`, pure, no IO. The request
is the whole template after the save, not a diff: `name`, `description` (`None` = no key), `variables`, and
`entries` in order. An entry is `Link(name)` or `File { target, merge_type: Option<String>, render, fragment }`, where
`fragment` is:
- `Written { path, bytes, executable }`: content stored at `local/fragments/<name>/<path>` (ADR-019 §1).
- `Kept(fragment)`: a fragment path the stored template already uses, left where and as it is. This is how an edit
  keeps the files of a hand-made template (for example `claude-base`'s `claude/…`). A new template has none.

## Refusals (`AuthorError`, nothing planned)
- Name: `check_storable` (canonical, no `.git` segment) → `Library(InvalidName)`; taken → `TemplateExists`; an edit
  of a missing one → `UnknownTemplate`.
- Target: `check_storable` too, so `.git` in any case and anything outside the project are refused, naming
  `target` and the entry number. A written `path` is checked the same way.
- Variables: the `template.toml` name rules → `Library(InvalidVariable)`.
- The planned `template.toml` is flattened over a `PlannedStore` (the library as it will be): an unknown merge
  type, the same fragment and target twice, a missing link or a cycle is refused as flattening refuses it.
- Written fragments: two contents for one path → `ConflictingFragment`; one path inside another →
  `OverlappingFragments`. A new template may write only on free paths (no file, folder or file on the way) →
  `FragmentExists`; so a template `claude` cannot write over `claude/CLAUDE.md`. An edit may also change a file its
  own entries use, unless another template uses it too → `SharedFragment` (write it under another path instead).
- `Kept` naming a fragment the template does not use → `NotKept`.

## The plan
`AuthorPlan { template, kind: New | Edit, manifest, manifest_changed, writes, removals, entries, message }`.
- `manifest`: the new `template.toml`. An edit changes it with `toml_edit` only where the description,
  `forked-from`, variables or entries differ. An entry that stays keeps its table, comments included, matched by
  its parsed item. The text must parse back to exactly the wanted manifest, else it is written afresh (comments
  lost, meaning kept). `forked-from` stays; the description is written as the description save writes it
  (`library/editing-descriptions.md`). An unchanged request gives the stored text byte for byte: `changes_nothing()`.
- `writes`: written fragments whose bytes or mode differ from the library's (`NewFragment`, path below
  `local/fragments/`).
- `removals`: files of fragments the stored template used, now used by no entry, **under `<name>/` only**, used by no
  other template (directly or through a directory fragment). A dropped directory fragment is listed file by file. A
  template whose `template.toml` cannot be read keeps a file when its text contains the file's path or one of its
  folders below the top one (the top folder is the template's name, which every link names).
- `entries`: each `Item` with `risks: Vec<CodeRisk>` from `apply::risks_of(target, content, executable)`, as an apply
  marks it (ADR-008 §2, `history/plans/apply-plan.md`). Kept fragments are marked from the library; a directory
  fragment on each file's path below the target. `code_running_entries()` counts the marked ones.
- `message`: `Create template <name>` or `Change template <name>`.

## Storing
`LibraryWriter::store_template(&plan, read_at)`: one change, refused when stale or over uncommitted user work. Its
default answers `WriteError::Failed` ("cannot store an authored template yet") until the git adapter implements it
(TSK-082).

Tests: `crates/core/src/library/tests/author*.rs` (in-memory store).
