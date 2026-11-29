---
covers: [crates/core/src/library/layer.rs, crates/core/src/library/clash/**, crates/core/src/update/pinned.rs]
reviewed: 2026-11-28
---
# Adding to two versions side by side

How to add a pin form, a remedy or a walk over links without breaking the layers (`README.md`).

## Adding a pin form
A template a project pins is read by `Listed` (`include_listed`) at a `ReadFrom` (`Now`, `Release` by `at_version`,
`Commit`): `LayerPin::of` names it and `LayerKey` keys it by commit, so a new form is a variant of `ReadFrom` with its
`open` and its `LayerPin::of` arm. Add a `LayerPin` variant only for a state no other names, with its words in
`message.rs`.

## Adding a remedy
A new way a clash goes away (say, a newer release of the template itself): a function beside `latest_removing` in
`remedy.rs` that checks what the release holds and what flattening it reads (`Trial::removes_clash`), never guesses,
with cases in `clash_remedy.rs` where it must not be named.

## Adding a walk over links
Enter each layer once with `LayerKey::of(name, &from)`, after `locate_link` and the cycle check by name
(`../../links/extending.md`). **Worked example:** the lineage's `walked` was a set of names; keying it by layer is the
whole change, and `the_lineage_walks_both_versions_as_flattening_does` catches the name key.

