---
covers: [crates/core/src/library/layer.rs, crates/core/src/library/clash/**]
reviewed: 2026-11-28
---
# Extending two versions side by side

Where to start reading layers and the clash warning, how to show the warning, and what a change must keep (`../README.md`).

## Reading order
1. `crates/core/src/library/layer.rs`: `LayerPin` and `LayerPin::of`, `LayerKey`, then `Layer` and `Linker`, what the walk records.
2. `flatten.rs`: `flatten_list`, `flatten_listed` and `flatten_at` over `walk_listed`, which keeps the layers (`Walked`).
3. `flatten/walk.rs`: `include_listed` (into `include_reference` when it is the trial's replaced layer, `replacing_listed`), `include_reference` and `include_link`, each into `include_located` (`walk/located.rs`, `Replacement`), then `enters` (cycle by name, diamond by `LayerKey`), `record_reach` (diamonds) and `include`, which records the layer; `flatten/named.rs`, `flatten/level.rs` `settled`.
4. `lineage/walk.rs` `expand`: the second walk keyed by layer.
5. `clash.rs` `clashes` and `clashes_listed`, then `clash/find.rs` (pure), `clash/remedy.rs` (the versions port) and `remedy/trial.rs`, `clash/message.rs`.
6. The tests (`testing.md`); each opens with the break it catches.

## Showing the warning (plans, `ctxm status`)
Call `clashes(library, &templates)` with the library and the names the caller flattens, or `clashes_listed(library, &listed)` with the `Listed` templates a project pinned (`ReadFrom` per template, `update/pinned.rs`: `listed_at_pins` for status, `listed_at` for plans, which still reads the opened commit as now; both resolve a commit pin to its full lower-case id), so the two agree; the core decides, the adapter prints. A project reads a commit pin as `ReadFrom::Commit`, never `Now`, so a version released at that commit is the same layer.
- A line: the `Clash`'s `Display`, escaped already (`show`).
- A record: print the fields; escape names once (CLI rule 5). A fixed word for the pin's kind (a version, a commit, read now) goes into `words.rs` with `docs/cli.md` and `docs/api/openapi.yaml`, as their header says.
- `line_at_commit` is for a caller that reads the library `Now` at a commit it holds (plans); status never reads `Now`, so its warning names a commit.

## What must not change
- Only `LayerKey` decides what one layer is, for flattening and the lineage alike.
- A cycle is found by name.
- The warning is a result beside the flattening: no entry depends on it.
- The later layer in link order wins (`settle`); the warning never picks another.
- A remedy is named only when its `template.toml` links the template only at the newer version and the request, flattened again with it where the project can change the link, reads no older layer.

| Item | What it covers |
|---|---|
| `adding.md` | Adding a pin form, a remedy, a walk over links |
| `testing.md` | The test library and the test files |
