---
covers: [crates/core/**]
reviewed: 2026-10-12
---
# Library model

The library is a git repository of plain files holding fragments and templates (ADR-005). The core reads it through
the `LibraryStore` port and writes it through `LibraryWriter`; templates, `template.toml`, flattening (TSK-010), the git
adapter (TSK-012) and join by copy (TSK-022) are built.

| Item | What it covers |
|---|---|
| `templates.md` | Fragments, `template.toml`, target paths, merge types |
| `template-toml.md` | The `template.toml` format with a complete example, flattening |
| `joining.md` | Join by link and by copy, the flattened preview |
| `storage-and-pins.md` | Git storage, sections, pins, subscriptions |
