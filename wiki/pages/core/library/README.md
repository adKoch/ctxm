---
covers: [crates/core/**]
reviewed: 2026-11-16
---
# Library model

The library is a git repository of plain files holding fragments and templates (ADR-005). The core reads it through
the `LibraryStore` port and writes it through `LibraryWriter`; templates, `template.toml`, flattening, the git adapter
and join by copy are built. The three writes (a copy, a description, an authored template): `writes/`.

| Item | What it covers |
|---|---|
| `templates/` | Fragments, `template.toml`, target paths, merge types (`README.md`); the `template.toml` format with an example (`template-toml.md`); resolving links: entry order, overriding, variables, cycles, the own layer (`flattening.md`) |
| `joining.md` | Join by link and by copy, the flattened preview |
| `lineage.md` | What a template inherits from: direct, indirect and forked-from sources (REQ-006) |
| `following-and-copying.md` | Composing that follows some sources and copies others; clashes; description |
| `writes/` | The three writes: storing a copy, changing a description, planning and storing an authored template |
| `storage-and-pins.md` | Git storage, sections, pins, subscriptions |
| `versions/` | Template versions: the grammar and what it refuses, the order and the latest, `<name>@<version>` in links, arguments and tags (`README.md`, `refusals.md`); extending the model (`extending.md`) |
| `git-dependencies.md` | The git adapter's `git2` features, the `idna_adapter` pin, vendored C licenses |
