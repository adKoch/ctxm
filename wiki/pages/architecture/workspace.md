---
covers: [Cargo.toml, crates/core/**, crates/cli/**, crates/server/**]
reviewed: 2026-10-12
---
# The hexagonal workspace

Planned layout (ADR-002): a Rust workspace with three kinds of crate.

| Crate | Owns |
|---|---|
| `core` | The model (fragments, templates, strategies), format handlers, rendering, merging, history |
| `cli` | The `ctxm` command, built with clap |
| `server` | REST API with axum, serves the web UI, owns a git-backed library |

Adapters of the ports (a local git library built on `git2`, later a remote HTTP library) are separate from the core; their crate
placement is decided by the task that builds them.

## Dependency direction
`cli` and `server` depend on `core`; adapters depend on `core`'s port traits; `core` depends on nothing of them.
The web UI (`web/`, Svelte + CodeMirror) talks to the server only through its API.

- **Rule (ADR-002):** `core` knows no adapters.
- **Rule (ADR-002):** apply, update and status always run where the project lives (the CLI, or a server running on
  that machine).

## Crates
Approved by the v0.1 plan, each added by the task named there: `clap`, `diffy` (3-way text merge),
`pulldown-cmark`, `toml_edit`, `serde` and `toml`, `minijinja`, `git2` (feature `vendored-libgit2`, git adapter),
`tempfile` (dev only); `axum` with the server tasks. Transitive dependencies of an approved crate are accepted
(`diffy` pulls in `nu-ansi-term`, a terminal-styling crate it cannot turn off; the core never calls it). This is how
the Leader decided ADR-002 for TSK-002, not a general policy. The core's own code calls no terminal, IO or process API.

- **Rule (ADR-002):** a dependency is added only by the task that confirms it; do not add one outside a task.
- **Rule (ADR-009):** `ctxm` is one binary that needs no `git` or libgit2 installed at run time; no code calls the
  `git` binary (including `git merge-file`).

## Toolchains
Rust from the first task; Node arrives with the first web UI task. Both come from the flake (ADR-002).

See `ports-and-adapters.md`, `modes.md`, `../development/rust-workspace.md`.
