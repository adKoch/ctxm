---
covers: [crates/core/src/library/author/**, crates/core/src/library/writer.rs]
reviewed: 2026-11-09
---
# Authoring a template

The core plans a template written in ctxm, new or an edit of a local one, as one checked `AuthorPlan` that a
`LibraryWriter` stores as one change (TSK-081; REQ-004, ADR-019).

## Input
`plan_new_template(store, &AuthorRequest)` and `plan_template_edit(store, &AuthorRequest)`, pure, no IO. The request
is the whole template after the save, not a diff: `name`, `description` (`None` = no key), `variables`, and
`entries` in order. An entry is `Link(name)` or `File { target, merge_type: Option<String>, render, fragment }`, where
`fragment` is:
- `Written { path, bytes, executable }`: content stored at `local/fragments/<name>/<path>` (ADR-019 §1), such as
  `claude/CLAUDE.md`.
- `Kept(fragment)`: a fragment path the stored template already uses, left where and as it is. This is how an edit
  keeps the files of a hand-made template. A new template has none.

A caller that adds files without a merge type of its own (`template add <folder>`, TSK-109) asks
`AuthoredFile::format_merge_type(target)` (`author/format_default.rs`): the merge type an apply uses for that target
when the entry sets none (`apply/format.rs::default_merge_type`: `markdown-merge`, `toml-merge`, `json-merge`), or
`None`. It is the same function apply uses, so the two cannot drift; the caller writes the answer into the entry.

## Refusals (`AuthorError`, nothing planned)
- Name: `check_template_name` → `Library(InvalidName)`; taken → `TemplateExists`; an edit of a missing one →
  `UnknownTemplate`.
- Target and written `path`: `check_storable` (`.git` in any case, outside the project), naming field and entry.
- Variables: the `template.toml` name rules → `Library(InvalidVariable)`.
- The planned `template.toml` is flattened over a `PlannedStore` (the library as it will be): an unknown merge
  type, the same fragment and target twice, a missing link or a cycle is refused as flattening refuses it.
- An own entry's merge type its target's handler lacks (`append` on `CLAUDE.md`; per file below a folder) →
  `UnsupportedMergeType`, from `FormatHandler::check_merge_type`, which apply asks too (`../../formats/merge-types.md`).
- Written fragments: two contents for one path → `ConflictingFragment`; one path inside another →
  `OverlappingFragments`. A new template may write only on free paths (no file, folder or file on the way) →
  `FragmentExists`. An edit may also change a file its own entries
  use. A file another template uses, or a new file inside another template's directory fragment, is
  `SharedFragment`. A path the template drops in the same save still counts as used (`t/a` → `t/a/b` is
  `FragmentExists`): save the drop first.
- `Kept` naming a fragment the template does not use → `NotKept`.

## The plan
`AuthorPlan { template, kind, manifest, manifest_changed, writes, removals, entries, message }`: the fields and
what they hold are in `authoring-plan.md`.

## Storing
`LibraryWriter::store_template(&plan, read_at)`: one change, refused when stale or over uncommitted work. Git:
`storing-authored-templates.md`.

Tests: `crates/core/src/library/tests/author*.rs`.
