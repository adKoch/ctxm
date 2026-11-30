---
covers: [crates/**, flake.nix]
reviewed: 2026-11-29
---
# Architecture

Cross-cutting design of `ctxm`, a Rust workspace (ADR-002): how the crates fit together, what they depend on and how
errors and shared words cross them. Product areas have their own folders.

| Item | What it covers |
|---|---|
| `workspace.md` | The crates, what each owns, what depends on what |
| `ports-and-adapters.md` | The ports (library, releases, project files) and their adapters |
| `project-fs-adapter.md` | The project files adapter: order of steps, rollback, modes, second names |
| `modes.md` | Local and hosted operation, where apply runs |
| `dependencies.md` | The accepted crates, their features, what is heavy and who decides |
| `error-types.md` | The error types of each crate, how errors are printed, escaping |
| `shared-words/` | The fixed words that cross crates and the places a new one changes (`README.md`); adding a word list of an enum (`adding.md`) |
| `glossary/` | Every term of the project (library, project, version, process terms): meaning, where defined, retired names; the domains and behaviours |
| `toolchain/` | What the flake pins, the default shell and the shells for large downloads, the npm advisory database, the default-shell check, updating, setup |
