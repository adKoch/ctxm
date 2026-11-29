---
covers: [crates/core/src/library/layer.rs, crates/core/src/library/flatten/walk.rs, crates/core/src/library/flatten/walk/**, crates/core/src/library/flatten/named.rs]
reviewed: 2026-11-28
---
# Two versions side by side

How one template read at two pins becomes two layers and which one wins an entry both write (behaviour
`use-two-versions`); the warning that names them is `clash.md`.

- **Rule (REQ-010 §2.4a):** two versions of one template in one project are flattened as separate layers in link order;
  where they write the same entry, the later one wins.
- **Rule (REQ-010 g):** a version and a commit pin of one template are two layers the same way, warned the same way.
- **Rule (REQ-010 k):** the same entry is the same fragment and target.
- **Rule (REQ-010 d):** the warning names the entry, both pins, and a newer released version that would remove the
  clash.

## Layers
A layer is a template read at one state of the library (`layer.rs`). `LayerPin` names the state: `Version(Release)` for
a link that named a version, `Commit(id)` for a template reached by a plain link inside another template's release or
pinned by a project to a commit (`ReadFrom::Commit`), `Now` for the library as the caller opened it (unreleased work in
`show`; a template of a project pinned to the commit the library is opened at).
- Flattening (`flatten/walk.rs`) and the lineage (`lineage/walk.rs`) enter each layer once, keyed by `LayerKey`: the
  template and the commit it is read at, `Now` its own. A template reached again at one pin is a diamond and adds
  nothing; at another pin it is walked again. Two releases tagged on one commit are one layer, named by the pin met
  first.
- A cycle is still found by name (`coding@2.0` inside `coding@1.0`).
- Settling is unchanged (`../../templates/flattening.md`): the first place keeps the position, the later layer's entry
  wins, an own entry beats both. Each entry keeps its layer's `read_from`.
- The lineage lists a template once by name (the API's `Ancestor` has no version), but walks every layer: what only the
  second version links is listed, its problems noted.

## A template at a version
`flatten_at(library, &reference)` reads `coding@2.0` as a link with that version does; without a version, as `flatten`.
A version with no release is `UnknownVersion`, `linked_from: None`
(`` `coding@9.9` is no release of `coding`; name a version it has ``). It is behind `ctxm show <template>@<version>` and
the API's template at a version.

## Templates a project pinned
`flatten_listed(library, &[Listed])` flattens the templates a caller names, each from its own `ReadFrom` (`Now`, a
release by `ReadFrom::at_version`, or `Commit`), as a project reads what it pinned
(`../../../history/plans/update/pins.md`); a plain link inside one is read where its linker is.

## For a project
`clashes_listed(library, &listed)` is `clashes` for templates each read at its own pin; `clashes` calls it with every
template `Now`. `project_versions` (`../../../history/status-and-diff/versions.md`) groups its clashes per pair of pins
for `ctxm status`, and every plan the core makes carries the same groups (`../../../history/plans/update/clashes.md`).
The CLI's reviews show a plan's warning as `ctxm status` shows it: `apply` (a first or an added template), the draft's
apply, `draft show`, `update`, `update --all` and `unapply --template`
(`../../../../cli/output-and-exit-codes/clash-warning.md`).

The API carries a plan's warning: `getIncoming` and `getDraftPreview` answer the groups, or one fixed word when the
clashes could not be read, in `clashes` (`../../../../server/plan-warnings/README.md`).

| Item | What it covers |
|---|---|
| `clash.md` | The clash warning and its remedy |
| `extending/` | Reading order, showing the warning, a pin form, a remedy, tests |
