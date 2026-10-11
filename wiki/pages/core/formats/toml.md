---
covers: [crates/core/**, tests/vectors/toml/**]
reviewed: 2026-10-11
---
# TOML handler

Approved design (ADR-006); planned. Unit of merge: table, then key.

- Adds missing keys, overrides per key, keeps comments (`toml_edit`, approved in the v0.1 plan; ADR-006).
- Arrays of tables are not merged by element in 0.1: they are replaced as a whole.
- `key-merge` is the default strategy for existing TOML targets (ADR-003).
- On update, merges go per key first, then line-based 3-way (ADR-004).

- **Rule (ADR-006):** comments and formatting are preserved.
- **Rule (ADR-006):** golden vectors in `tests/vectors/toml/`.
