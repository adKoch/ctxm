---
covers: [crates/core/src/library/presets/**, crates/core/src/library/store.rs, crates/library-git/src/library_at.rs, crates/library-git/src/tree.rs]
reviewed: 2026-12-13
---
# Composable variable presets

How library-level `local/presets/<name>.toml` files and template-local `[presets.<name>]` tables define, validate,
compose, and resolve variable presets at a template's pinned commit (REQ-014).

- **Rule (REQ-014 §2.6):** preset names match `[A-Za-z0-9_-]+`; library presets live at `local/presets/<name>.toml`
  with optional `[preset] description` and `[variables]`, unknown keys refused; template-local `[presets.<name>]`
  tables are allowed only in `format = 2` manifests and override library presets of the same name.
- **Rule (REQ-014 §2.7):** when a template is read at a pinned version or commit (`ReadFrom`), its library presets
  are read from the same commit.
- **Rule (REQ-014 §2.8):** preset lists are ordered (later wins); empty or duplicate lists (`p1,p1`) are refused.
- **Rule (REQ-014 §2.9):** `[[entry]] link = "..."` takes no presets.

## How it works
- `check_preset_name`, `check_preset_list`, and `parse_preset_list` (`presets/name.rs`) own the single grammar and
  list checks reused across manifest parsing, resolution, CLI flags, and server query guards.
- `PresetFile::parse` (`presets/file.rs`) parses `local/presets/<name>.toml` with `deny_unknown_fields` and checks
  every variable key with `variables::problem_with` (forbidding non-identifiers and reserved names like `project`
  and `true`).
- `LibraryStore::read_preset` and `LibraryStore::list_presets` (`store.rs`) expose library presets on the port;
  `GitLibrary` reads them through `LibraryAt` from committed trees only, refusing symlinks at `local/presets` or
  `local/presets/<name>.toml`.
- `PresetScope::of_manifest(library, &manifest, &from)` (`presets/resolve.rs`) opens `from` once and resolves an
  ordered preset list (`resolve`) or lists all available presets (`list_available`) with template-local overrides.

## Reading guide
1. `crates/core/src/library/presets/name.rs` — preset name grammar and ordered list checks.
2. `crates/core/src/library/presets/file.rs` — `PresetFile` TOML schema and variable checks.
3. `crates/core/src/library/presets/error.rs` — `PresetError` with escaped untrusted names.
4. `crates/core/src/library/presets/resolve.rs` — `PresetScope`, pinned `ReadFrom` lookup, and `PresetSummary`.
5. `crates/library-git/src/library_at.rs` and `tree.rs` — committed-tree reads and symlink refusal.

## Extension note
- CLI flags (`-p`/`--preset`, `1C`/`2C`), instance shorthands (`template(p1,p2)`, `2A`), and server query guards
  (`preset=`, `3A`) should call `parse_preset_list` and `check_preset_list` instead of re-implementing name or
  duplicate checks, and resolve variables via `PresetScope::resolve` before building `RenderContext::from_layers`.
- **Must not change:** preset names stay strictly `[A-Za-z0-9_-]+`, unknown keys in preset TOML stay refused,
  `ReadFrom` pins must never fall back to `HEAD`, and `GitLibrary` must never follow symlinks or read uncommitted
  preset files.

See `template-toml.md`, `target-rendering.md`, `../git-library-adapter.md`, `../../rendering/README.md`.
