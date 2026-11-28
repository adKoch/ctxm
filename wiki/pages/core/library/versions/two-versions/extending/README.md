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
5. `clash.rs` `clashes` and `clashes_listed`, then `clash/find.rs` (pure), `clash/remedy.rs` (the versions port) and
   `remedy/trial.rs`, `clash/message.rs`, `clash/groups.rs` (per pair of pins) and `clash/plan.rs` (a plan's warning).
6. The tests (`testing.md`); each opens with the break it catches.

## Showing the warning (plans, `ctxm status`)
The core decides, the adapter prints; status and every plan find the clashes from the pins they flattened, so they
agree.
- A plan calls `clashes_of_plan(library, &listed, opened)` (`clash/plan.rs`) with the `listed_at` list it flattened
  (`update/pinned.rs`) and the commit the library is opened at. It reads a layer held as that commit (`ReadFrom::Now`)
  as `ReadFrom::Commit`, so a version released there is the same layer and the warning names a commit, never `now`;
  it groups the clashes and gives `PlanClashes`.
- Status calls `clashes_listed(library, &listed)` with `listed_at_pins`, which reads a commit pin as `ReadFrom::Commit`,
  never `Now`, and groups them with `group_clashes`. Both resolve a commit pin to its full lower-case id.
- `clashes(library, &templates)` is for a caller that flattens names as the library is now.
- A line: the `Clash`'s `Display` or a `ClashGroup`'s `headline`, escaped already (`show`).
- A record: print the fields; escape names once (CLI rule 5). A fixed word for the pin's kind (a version, a commit, read
  now) goes into `words.rs` with `docs/cli.md` and `docs/api/openapi.yaml`, as their header says.
- `line_at_commit` names `Now` as a commit for a caller that reads `Now` at a commit it holds; no plan or status does,
  as both turn that layer into its commit first.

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
