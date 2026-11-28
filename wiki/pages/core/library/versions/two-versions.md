---
covers: [crates/core/src/library/layer.rs, crates/core/src/library/clash.rs, crates/core/src/library/clash/**, crates/core/src/library/flatten/walk.rs, crates/core/src/library/flatten/named.rs]
reviewed: 2026-11-28
---
# Two versions side by side

How one template read at two pins becomes two layers, which one wins an entry both write, and the clash warning that names them (behaviour `use-two-versions`).

- **Rule (REQ-010 §2.4a):** two versions of one template in one project are flattened as separate layers in link order; where they write the same entry, the later one wins.
- **Rule (REQ-010 g):** a version and a commit pin of one template are two layers the same way, warned the same way.
- **Rule (REQ-010 k):** the same entry is the same fragment and target.
- **Rule (REQ-010 d):** the warning names the entry, both pins, and a newer released version that would remove the clash.

## Layers
A layer is a template read at one state of the library (`layer.rs`). `LayerPin` names the state: `Version(Release)` for a link that named a version, `Commit(id)` for a template reached by a plain link inside another template's release, `Now` for the library as the caller opened it (unreleased work in `show`; a project's commit pin in its plans, the project naming that commit).
- Flattening (`flatten/walk.rs`) and the lineage (`lineage/walk.rs`) enter each layer once, keyed by `LayerKey`: the template and the commit it is read at, `Now` its own. A template reached again at one pin is a diamond and adds nothing; at another pin it is walked again. Two releases tagged on one commit are one layer, named by the pin met first.
- A cycle is still found by name: `coding@2.0` reached from inside `coding@1.0` is one.
- Settling is unchanged (`../templates/flattening.md`): the first place keeps the position, the later layer's entry wins, an own entry beats both. Each entry keeps its layer's `read_from`.
- The lineage lists a template once by name (the API's `Ancestor` has no version), but walks every layer, so what only the second version links is listed and its problems are noted as flattening refuses them.

## The clash warning
`clashes(library, &templates)` (`clash.rs`) flattens as `flatten_list` does and returns the `Clash`es; the flattening is unchanged. For each entry used whose template has another layer writing the same fragment and target: `template`, `fragment`, `target`, `used` (the later pin), `replaced`, `removed_by`. An entry a linking template overrides is that template's, so no clash. `Display` gives one escaped line: ``` `coding@2.0` and `coding@3.0` both write `coding/rule.md` to `RULE.md`; `coding@3.0`, linked later, is used; `python@1.1` links `coding@3.0` only and would remove the clash ```. A commit pin reads ``` `extra` at commit `<id>` ```, `Now` ``` `coding` without a version ```; `clash.line_at_commit(commit)` (a `ClashLine`) names `Now` as that commit instead, for a caller that read the library at one (a project, REQ-010 A1.4). "Linked later" holds for templates the caller lists too: a list is read as a links-only template linking them in order (ADR-022 §1).

`removed_by` (`clash/remedy.rs`) is a `Remedy { release, links }`: the latest release of the template linking the older version, newer than the release read, that would leave only the newer layer: its `template.toml` links the template only at the newer version, and flattening it (`layers_at`) reads the template at no other commit, through any link. It is looked for only when both pins are versions (a commit has no place in the order), the older layer has one linker alone (`Layer::reached_by`; a diamond records every linker, and with two the clash stays whichever one moves) and that linker was read at a release of its own; a linker read without a version has no newer release. A release whose `template.toml` does not read, or that does not flatten, is skipped; a store that fails is an error. The remedy is looked up once per pair of layers, however many entries they share.

## A template at a version
`flatten_at(library, &reference)` flattens `coding@2.0` as at that release, as a link with that version reads it; without a version, as `flatten`. A version with no release is `UnknownVersion` with `linked_from: None` (`` `coding@9.9` is no release of `coding`; name a version it has ``). It is the core function behind `ctxm show <template>@<version>` and the API's template at a version.

## Not yet
No plan, `ctxm status`, porcelain kind or API field shows the warning yet; a project's templates are all read `Now`.

Extending: `two-versions-extending.md`.
