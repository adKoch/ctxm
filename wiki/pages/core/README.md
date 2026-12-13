---
covers: [crates/core/**]
reviewed: 2026-12-13
---
# The core crate

Pure domain engine for `ctxm`: library model, format handlers, MiniJinja rendering, 3-way merging, drafts, plans and
project history, with no adapter dependencies (ADR-002).

## How it works and key flows
Every operation runs as a pure pipeline over injected ports:
1. **Read and flatten (`library/`):** load fragments, `template.toml` manifests and release tags through `LibraryStore`
   and `ReleaseStore`; resolve links, version pins, overrides, variables and own layers into an ordered entry list.
2. **Render (`rendering/`):** expand opt-in (`render = true`) fragments with MiniJinja (`Renderer`, `RenderContext`)
   using template defaults, outer-template overrides, project values and `ProjectBuiltins`.
3. **Combine and merge (`formats/`):** dispatch each target path to its `FormatHandler` (Markdown, TOML, JSON, plain
   text or whole-file) for initial `combine` or 3-way `merge` on update.
4. **Plan and record (`history/`):** compute pure `ApplyPlan`, `UpdatePlan`, `UnapplyPlan` or `Draft` previews against
   `.ctxm/ctxm.lock` and current files; adapters execute the plan atomically through `ProjectFiles`.

## Boundaries and invariants
- **Pure core (ADR-002):** `core` depends on no other workspace crate and uses no IO, terminal or network crate.
- **Render before merge (ADR-007):** 3-way updates operate on rendered bytes; changing a variable acts like a template
  update. Rendering errors are reported per fragment before any write.
- **Format preservation (ADR-006):** handlers preserve formatting and comments; every handler change ships with golden
  vectors in `tests/vectors/`.
- **Path and state safety:** every target path is validated relative and inside the project; plans bind to library
  commit and project state so stale plans refuse.

## Design rationale and gotchas
Keeping all merge, rendering and planning logic pure lets CLI, local server and a future hosted server share one engine
(`../owner/design-rationale.md`). Known gotchas:
- `core`'s 17 source modules map onto the 4 wiki folders below (`../architecture/glossary/behaviours/README.md`).
- Shared protocol words live in `crates/core/src/words.rs` (`../architecture/shared-words/README.md`).
- Format-handler edge cases (BOM, CRLF, `diffy` alignment, `toml_edit` quirks) are catalogued in `formats/pitfalls/`.

| Item | What it covers |
|---|---|
| `library/` | Fragments, templates, merge types, joining, git-backed storage, versions and pins; the writes (`library/writes/`) |
| `formats/` | Format handlers: Markdown, TOML, JSON, plain text, whole file, line merge and pitfalls |
| `rendering/` | MiniJinja variables, opt-in rendering, sandbox rules |
| `history/` | `.ctxm/`, version pins, plans, 3-way update, unapply, resolve, status/diff, registry |
