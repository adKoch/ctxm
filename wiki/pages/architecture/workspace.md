---
covers: [Cargo.toml, crates/core/**, crates/cli/**, crates/server/**]
reviewed: 2026-10-11
---
# The hexagonal workspace

Planned layout (ADR-002): a Rust workspace with three kinds of crate.

| Crate | Owns |
|---|---|
| `core` | The model (fragments, templates, strategies), format handlers, rendering, merging, history |
| `cli` | The `ctxm` command, built with clap |
| `server` | REST API with axum, serves the web UI, owns a git-backed library |

Adapters of the ports (a local git library, later a remote HTTP library) are separate from the core; their crate
placement is decided by the task that builds them.

## Dependency direction
`cli` and `server` depend on `core`; adapters depend on `core`'s port traits; `core` depends on nothing of them.
The web UI (`web/`, Svelte + CodeMirror) talks to the server only through its API.

- **Rule (ADR-002):** `core` knows no adapters.
- **Rule (ADR-002):** apply, update and status always run where the project lives (the CLI, or a server running on
  that machine).

## Candidate crates
`minijinja`, `toml_edit`, `pulldown-cmark` or `comrak`, `gix` or `git2`, `diffy` or `git merge-file`, `axum`,
`clap`. Each is confirmed by the task that adds it (ADR-002); do not add one outside a task.

## Toolchains
Rust from the first task; Node arrives with the first web UI task. Both come from the flake (ADR-002).

See `ports-and-adapters.md`, `modes.md`, `../development/rust-workspace.md`.
