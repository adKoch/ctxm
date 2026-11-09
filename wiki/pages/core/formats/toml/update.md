---
covers: [crates/core/**, tests/vectors/toml/**]
reviewed: 2026-10-31
---
# TOML handler: update

The 3-way `merge` of the TOML handler; the combine types are in `README.md`.

Per key first (ADR-004): a key changed on one side only takes that side (a key removed by the new render is removed);
equal changes are no change; different changes of the same key (a removal counts) are a conflict. Tables on both
sides merge recursively. The file's layout and comments win: comment-only changes in the new render are dropped, and
a value is compared as written (`[1,2]` and `[1, 2]` differ). A conflict between plain values replaces the key's line
with a marked block (`../line-merge/conflict-markers.md`) of `key = value` lines for ours, original and theirs, naming the full
dotted path (`serde.version`). If an input is not valid TOML, or a conflict involves a table or an array of tables
(no key line shows it), the line-based 3-way merge runs instead: an update is never refused.

- **Rule (ADR-006):** comments and formatting are preserved.
- **Rule (ADR-006):** golden vectors in `tests/vectors/toml/` (include Cargo.toml- and pyproject.toml-shaped files).
- `toml-merge` is the default merge type for existing TOML targets (ADR-003, ADR-011).

`toml_edit` pitfalls (line endings, dotted keys, how an `Item` renders): `../handler-pitfalls.md`.
