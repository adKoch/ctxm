---
covers: [crates/core/**]
reviewed: 2026-11-27
---
# Library model

The library is a git repository of plain files holding fragments and templates (ADR-005). The core reads it through
the `LibraryStore` port, reads its releases through `ReleaseStore`, and writes it through `LibraryWriter` and `ReleaseWriter`; templates, `template.toml`, flattening, the git adapter
and join by copy are built. The three writes (a copy, a description, an authored template): `writes/`.

| Item | What it covers |
|---|---|
| `templates/` | Fragments, `template.toml`, target paths, merge types (`README.md`); the `template.toml` format with an example (`template-toml.md`); resolving links: entry order, overriding, variables, cycles, the own layer (`flattening.md`) |
| `joining.md` | Join by link and by copy, the flattened preview |
| `lineage.md` | What a template inherits from: direct, indirect and forked-from sources (REQ-006) |
| `following-and-copying.md` | Composing that follows some sources and copies others; clashes; description |
| `writes/` | The three writes: storing a copy, changing a description, planning and storing an authored template |
| `storage-and-pins.md` | Sections, pins, subscriptions |
| `git-library-adapter.md` | The git adapter: opening at a commit, layout, symlinks, writes |
| `versions/` | Template versions: the grammar, the order and the latest, `<name>@<version>` (`README.md`, `refusals.md`); the versions port, `ReleaseStore` and `ReleaseWriter`, on git too (`port/`); following a link with a version (`links/`); planning a release (`releasing/`); the library's version warnings (`status.md`); two versions side by side and the clash warning (`two-versions/`); extending (`extending.md`) |
| `git-dependencies.md` | The git adapter's `git2` features, the `idna_adapter` pin, vendored C licenses |

Shared pieces of `library/`: `overlay.rs` holds `TemplateOverlay`, a store with one template's `template.toml` text replaced (a copy's new links, a release's text); `toml_text.rs` holds `toml_string`, a name or version written as a TOML string; `landing.rs` holds `landings`, where a fragment's files land in a project, each with its content, for authoring and for a release's files and code marks.
