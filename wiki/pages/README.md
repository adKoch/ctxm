---
covers: []
reviewed: 2026-10-11
---
# Wiki pages

The map of the wiki; how it works is in `../guidelines.md`. Planned areas hold their approved design (REQ-001,
ADR-001..008) until a task builds them; a page says so where it describes unbuilt code.

| Item | What it covers |
|---|---|
| `architecture/` | The hexagonal Rust workspace, ports and adapters, who depends on whom, local and hosted modes |
| `development/` | Rust workspace conventions, scripts, golden vector layout, writing wiki pages |
| `testing/` | Verification tiers, golden vectors, end-to-end tests on temporary projects |
| `core/` | The core crate: library model, format handlers, rendering, project history |
| `cli/` | The `ctxm` command line: commands, library location, output and exit codes (planned) |
| `server/` | The axum server (planned) |
| `web-ui/` | The Svelte + CodeMirror web UI (planned) |
| `security/` | Review before code runs, path safety, uploads, credentials |
| `glossary/` | Every term of the project: meaning, where defined, retired names |
