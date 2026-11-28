---
covers: [crates/core/src/library/layer.rs, crates/core/src/library/clash.rs, crates/core/src/library/clash/**, crates/core/src/library/flatten/walk.rs, crates/core/src/library/flatten/walk/**, crates/core/src/library/flatten/named.rs]
reviewed: 2026-11-28
---
# Two versions side by side

How one template read at two pins becomes two layers, which one wins an entry both write, and the clash warning that names them (behaviour `use-two-versions`).

- **Rule (REQ-010 §2.4a):** two versions of one template in one project are flattened as separate layers in link order; where they write the same entry, the later one wins.
- **Rule (REQ-010 g):** a version and a commit pin of one template are two layers the same way, warned the same way.
- **Rule (REQ-010 k):** the same entry is the same fragment and target.
- **Rule (REQ-010 d):** the warning names the entry, both pins, and a newer released version that would remove the clash.

## Layers
A layer is a template read at one state of the library (`layer.rs`). `LayerPin` names the state: `Version(Release)` for a link that named a version, `Commit(id)` for a template reached by a plain link inside another template's release, `Now` for the library as the caller opened it (unreleased work in `show`; a project's commit pin in its plans).
- Flattening (`flatten/walk.rs`) and the lineage (`lineage/walk.rs`) enter each layer once, keyed by `LayerKey`: the template and the commit it is read at, `Now` its own. A template reached again at one pin is a diamond and adds nothing; at another pin it is walked again. Two releases tagged on one commit are one layer, named by the pin met first.
- A cycle is still found by name (`coding@2.0` inside `coding@1.0`).
- Settling is unchanged (`../templates/flattening.md`): the first place keeps the position, the later layer's entry wins, an own entry beats both. Each entry keeps its layer's `read_from`.
- The lineage lists a template once by name (the API's `Ancestor` has no version), but walks every layer: what only the second version links is listed, its problems noted.

## The clash warning
`clashes(library, &templates)` (`clash.rs`) flattens as `flatten_list` does and returns the `Clash`es; the flattening is unchanged: for each entry used that another layer of its template writes too, `template`, `fragment`, `target`, `used` (the later pin), `replaced`, `removed_by`. An entry a linking template overrides is no clash. `Display` gives one escaped line: ``` `coding@2.0` and `coding@3.0` both write `coding/rule.md` to `RULE.md`; `coding@3.0`, linked later, is used; `python@1.1` links `coding@3.0` only and would remove the clash ```. A commit pin reads ``` `extra` at commit `<id>` ```, `Now` ``` `coding` without a version ```; a project prints `line_at_commit(commit)` to name its commit (A1.4).

`removed_by` (`clash/remedy.rs`) is a `Remedy { release, links }`: the latest newer release of the older version's linker that removes the clash. Its `template.toml` links the template only at the newer version, and the whole request, flattened again with it in the linker's place wherever the project can change the link (a listed template or one read now), reads no layer of the older version. A linker linked inside a release cannot move: no remedy. Two versions only. A release that does not read or flatten is skipped; a store failure is an error.

## A template at a version
`flatten_at(library, &reference)` reads `coding@2.0` as a link with that version does; without a version, as `flatten`. A version with no release is `UnknownVersion`, `linked_from: None` (`` `coding@9.9` is no release of `coding`; name a version it has ``). It is behind `ctxm show <template>@<version>` and the API's template at a version.

## Not yet
No plan, `ctxm status`, porcelain kind or API field shows the warning yet; a project's templates are all read `Now`.

Extending: `two-versions-extending.md`.
