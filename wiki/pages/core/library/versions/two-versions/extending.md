---
covers: [crates/core/src/library/layer.rs, crates/core/src/library/clash/**, crates/core/src/library/tests/two_versions.rs, crates/core/src/library/tests/two_versions_support.rs, crates/core/src/library/tests/clash_warning.rs, crates/core/src/library/tests/clash_remedy.rs, crates/core/src/library/tests/clash_lines.rs, crates/core/src/library/tests/flatten_at.rs]
reviewed: 2026-11-28
---
# Extending two versions side by side

Where to start reading layers and the clash warning, how to show the warning, add a pin form or a remedy, how to test one, and what a change must keep (`README.md`).

## Reading order
1. `crates/core/src/library/layer.rs`: `LayerPin` and `LayerPin::of`, `LayerKey`, then `Layer` and `Linker`, what the walk records.
2. `flatten.rs`: `flatten_list` and `flatten_at` over `walk_list`, which keeps the layers (`Walked`).
3. `flatten/walk.rs`: `include_listed`, `include_reference` and `include_link`, each into `include_located` (`walk/located.rs`, `Replacement`), then `enters` (cycle by name, diamond by `LayerKey`), `record_reach` (diamonds) and `include`, which records the layer; `flatten/named.rs`, `flatten/level.rs` `settled`.
4. `lineage/walk.rs` `expand`: the second walk keyed by layer.
5. `clash.rs` `clashes`, then `clash/find.rs` (pure), `clash/remedy.rs` (the versions port) and `remedy/trial.rs`, `clash/message.rs`.
6. The tests below; each opens with the break it catches.

## Showing the warning (plans, `ctxm status`)
Call `clashes(library, &templates)` with the library and templates the caller flattens, so the two agree; the core decides, the adapter prints.
- A line: the `Clash`'s `Display`, escaped already (`show`).
- A record: print the fields; escape names once (CLI rule 5). A fixed word for the pin's kind (a version, a commit, read now) goes into `words.rs` with `docs/cli.md` and `docs/api/openapi.yaml`, as their header says.
- For a project, `LayerPin::Now` is the template's recorded commit pin: print `line_at_commit(commit)`, never `Display` (A1.4).

## Adding a pin form
A template a project pins is read by `Listed` (`include_listed`) at a `ReadFrom` (`Now`, `Release` by `at_version`, `Commit`): `LayerPin::of` names it and `LayerKey` keys it by commit, so a new form is a variant of `ReadFrom` with its `open` and its `LayerPin::of` arm. Add a `LayerPin` variant only for a state no other names, with its words in `message.rs`.

## Adding a remedy
A new way a clash goes away (say, a newer release of the template itself): a function beside `latest_removing` in `remedy.rs` that checks what the release holds and what flattening it reads (`Trial::removes_clash`), never guesses, with cases in `clash_remedy.rs` where it must not be named.

## Adding a walk over links
Enter each layer once with `LayerKey::of(name, &from)`, after `locate_link` and the cycle check by name (`../links/extending.md`). **Worked example:** the lineage's `walked` was a set of names; keying it by layer is the whole change, and `the_lineage_walks_both_versions_as_flattening_does` catches the name key.

## Testing
`two_versions_support.rs`: `TwoVersions::new()` is a library where `coding` was released at 2.0 and 3.0 (both write `RULE.md`; 2.0 `OLD.md`; 3.0 `NEW.md` and a plain link to `extra`), `python` links `coding@2.0` and `godot` `coding@3.0`, `python` was released at 1.0, 1.1 (linking `coding@3.0`) and 1.2. `with_template`, `with_release_of`, `library()`, `release`, `pin` (what a clash names), `coding_at` (an entry's `read_from`); `linking(&[...])` and `names(&[...])`.
- `two_versions.rs`: layers, the winner, a commit pin, one commit, the lineage.
- `clash_warning.rs`: the clash, the remedy, no remedy, an override, the line.
- `clash_remedy.rs`: two linkers, another link, a linker linked from a release, every changeable place, one lookup per pair.
- `clash_lines.rs`: commit pins, `line_at_commit`, escaping.
- `flatten_at.rs`: a version, none, a missing one.

## What must not change
- Only `LayerKey` decides what one layer is, for flattening and the lineage alike.
- A cycle is found by name.
- The warning is a result beside the flattening: no entry depends on it.
- The later layer in link order wins (`settle`); the warning never picks another.
- A remedy is named only when its `template.toml` links the template only at the newer version and the request, flattened again with it where the project can change the link, reads no older layer.
