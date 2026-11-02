---
covers: [crates/core/**]
reviewed: 2026-11-02
---
# The core crate

The model, format handlers, rendering, merging and history; knows no adapters (ADR-002). All pages describe the
approved design until a task builds it.

| Item | What it covers |
|---|---|
| `library/` | Fragments, templates, merge types, joining, git-backed storage and pins; the writes (`library/writes/`) |
| `formats/` | Format handlers: Markdown, TOML, plain text, whole file |
| `rendering/` | MiniJinja variables, opt-in rendering |
| `history/` | `.ctxm/`, 3-way update, unapply, registry |
