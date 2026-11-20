---
covers: [crates/core/**, tests/vectors/toml/**]
reviewed: 2026-11-10
---
# TOML handler: update

The 3-way `merge` of the TOML handler; the combine types are in `README.md`.

Per key first (ADR-004): a key changed on one side only takes that side (a key removed by the new render is removed);
equal changes are no change; different changes of the same key (a removal counts) are a conflict. Tables on both
sides merge recursively. The file's layout and comments win: comment-only changes in the new render are dropped
(except in a sub-table of a table the file removed: that is a conflict, TSK-120), and a value is compared as written
(`[1,2]` and `[1, 2]` differ). A table is compared with its sub-tables and arrays of tables (`items::fingerprint`;
`toml_edit` writes a `Table` as its own keys only), so a table one side removed or wrote inline and the other
extended with `[b.c]` is a conflict, not a clean update that drops `[b.c]` (TSK-120; unit tests
`a_table_the_new_render_extended_and_the_file_removed_is_a_conflict` and neighbours; vector
`update-table-removed-against-new-sub-table-is-conflict`). A table both sides keep stays in the file even when the
merge leaves it empty: a dotted or implicit table with no keys writes nothing in `toml_edit`, so it is then written as
an empty `[header]` (`three_way::keep_written`, TSK-122; base and ours `c.env = "s2"`, theirs `[c]` → `[c]`; vector
`update-dotted-table-emptied-by-new-render-is-kept`). A conflict between plain values replaces the key's line
with a marked block (`../line-merge/conflict-markers.md`) of `key = value` lines for ours, original and theirs,
naming the full dotted path (`serde.version`). If an input is not valid TOML, or a conflict involves a table or an
array of tables (no key line shows it), the line-based 3-way merge runs instead: an update is never refused.

A conflict found per key stays a conflict: the line merge can come out clean where the per-key merge saw a conflict
on a table, dropping a side's deletion (`../pitfalls/handler-pitfalls.md`, `diffy`). So when the per-key merge gives
up on an unmarkable conflict (`merge::conflicted_by_lines`, shared with the JSON update, TSK-121), a clean line merge
is not used: the whole file becomes one conflict, the three whole texts between the markers
(`../line-merge/conflict-markers.md`, "Whole-file conflict"; the shape of the JSON update's,
`../json/update/conflicts.md`). A conflicted line merge is kept as it is; invalid TOML still merges by lines alone.
Unit tests: `a_conflict_found_per_key_never_ends_clean_by_lines`,
`a_whole_file_conflict_of_a_crlf_file_has_crlf_markers`; vector `update-unmarkable-conflict-is-a-whole-file-conflict`.
Probe: `../../../testing/probes/formats/toml-triple-probes.md`.

- **Rule (ADR-006):** comments and formatting are preserved.
- **Rule (ADR-006):** golden vectors in `tests/vectors/toml/` (include Cargo.toml- and pyproject.toml-shaped files).
- `toml-merge` is the default merge type for existing TOML targets (ADR-003, ADR-011).

`toml_edit` pitfalls (line endings, dotted keys, how an `Item` renders): `../pitfalls/handler-pitfalls.md`.
