---
covers: [Cargo.toml, crates/core/**, crates/cli/**, crates/library-git/**, crates/project-fs/**, crates/server/**]
reviewed: 2026-11-20
---
# The hexagonal workspace

The workspace is a Rust workspace with the members below (ADR-002).

| Crate | Owns |
|---|---|
| `core` | The model (fragments, templates, merge types), format handlers, rendering, merging, history |
| `cli` | The `ctxm` command, built with clap |
| `server` | The local REST API with axum (`ctxm serve`), serves the web UI; reads and writes the library through the core |
| `library-git` | The git adapter of `LibraryStore` (`git2`) |
| `project-fs` | The adapter of `ProjectFiles`: the project folder on disk (std only) |
| `tests/e2e` | End-to-end tests and their fixtures (`../testing/e2e/README.md`) |

Adapters of the ports are separate crates under `crates/`; a remote HTTP library would get its own (packages `ctxm-library-git`, `ctxm-project-fs`; `ProjectDir`, TSK-028).

## Dependency direction
Allowed edges, as the manifests have them: `library-git`, `project-fs` and `server` depend on `core`; `server` also on both adapters; `cli` on `core`, both adapters and `server` (it starts `ctxm serve`); `tests/e2e` on `core` and `library-git`, and `server` uses it as a dev dependency. `core` depends on no crate of the workspace. No adapter depends on another.
The web UI (`web/`, Svelte + CodeMirror) talks to the server only through its API.

- **Rule (ADR-002):** `core` knows no adapters.
- **Rule (ADR-002):** apply, update and status always run where the project lives (the CLI, or a server running on
  that machine).

## Crates
The accepted crates, their features and who decides: `dependencies.md`. `diffy` pulls in `nu-ansi-term`, which it cannot turn off; that is a transitive dependency accepted as a trade-off (ADR-012).

- **Rule (ADR-002):** the core's own code uses no IO, terminal or network crate.
- **Rule (ADR-009):** `ctxm` is one binary that needs no `git` or libgit2 installed at run time; no code calls the
  `git` binary (including `git merge-file`).

## Toolchains
Rust and Node come from the flake (ADR-002; `toolchain/README.md`).
The released binary is built by the flake against musl and linked statically, the web UI and libgit2 inside
(TSK-021, `../development/packaging/README.md`); development builds stay glibc builds through `scripts/`.

See `ports-and-adapters.md`, `modes.md`, `../development/rust-workspace.md`.
