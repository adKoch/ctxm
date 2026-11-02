---
covers: [crates/core/**]
reviewed: 2026-10-11
---
# Library model

The library is a git repository of plain files holding fragments and templates (ADR-005). The core reads it through
the `LibraryStore` port and writes it through `LibraryWriter`; templates, `template.toml`, flattening, the git adapter
and join by copy are built. Planning a template written in ctxm (this folder is full): `../authoring.md`.

| Item | What it covers |
|---|---|
| `templates.md` | Fragments, `template.toml`, target paths, merge types |
| `template-toml.md` | The `template.toml` format with a complete example |
| `flattening.md` | Resolving links: entry order, overriding, variables, cycles |
| `joining.md` | Join by link and by copy, the flattened preview |
| `following-and-copying.md` | Composing that follows some sources and copies others; clashes; description |
| `writing-copies.md` | How the git library stores a copy: one commit, refusals, index handling |
| `editing-descriptions.md` | Changing a template's description: the text kept byte for byte, one commit, refusals |
| `storage-and-pins.md` | Git storage, sections, pins, subscriptions |
| `git-dependencies.md` | The git adapter's `git2` features, the `idna_adapter` pin, vendored C licenses |
