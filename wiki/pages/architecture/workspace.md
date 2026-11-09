---
covers: [Cargo.toml, crates/core/**, crates/cli/**, crates/library-git/**, crates/project-fs/**, crates/server/**]
reviewed: 2026-10-13
---
# The hexagonal workspace

Layout (ADR-002): a Rust workspace with three kinds of crate.

| Crate | Owns |
|---|---|
| `core` | The model (fragments, templates, merge types), format handlers, rendering, merging, history |
| `cli` | The `ctxm` command, built with clap |
| `server` | REST API with axum, serves the web UI, owns a git-backed library |

Adapters of the ports are separate crates under `crates/`: the local git library is `crates/library-git` (package
`ctxm-library-git`, on `git2`); a remote HTTP library would get its own. The project files on disk are
`crates/project-fs` (package `ctxm-project-fs`, `ProjectDir`, std only; TSK-028).

## Dependency direction
`cli` and `server` depend on `core`; adapters depend on `core`'s port traits; `core` depends on nothing of them.
The web UI (`web/`, Svelte + CodeMirror) talks to the server only through its API.

- **Rule (ADR-002):** `core` knows no adapters.
- **Rule (ADR-002):** apply, update and status always run where the project lives (the CLI, or a server running on
  that machine).

## Crates
Accepted so far: `clap`, `diffy` (3-way text merge), `pulldown-cmark`, `toml_edit`, `serde` and `toml`,
`minijinja`, `sha2` (plan identifier), `git2` (feature `vendored-libgit2`, git adapter), `tempfile` (dev only);
for the server (TSK-018) `axum` (features `http1`, `json`, `query`, `tokio`), `tokio`
(`rt`, `net`), `base64`, `getrandom` and `serde_json`, and `serde_norway` (dev only, to read the contract).
`diffy` pulls in `nu-ansi-term`, a terminal-styling crate it cannot turn off; the core never calls it. That is an
example of a transitive dependency accepted as part of a trade-off (ADR-012). The core's own code calls no terminal,
IO or process API.

- **Rule (ADR-012):** any agent may propose a dependency; the worker justifies it in the Submission (purpose,
  alternatives, transitive dependencies, license, maintenance, build impact), and the reviewer weighs the trade-off
  and decides. Rejected is a blocking finding.
- **Rule (ADR-012):** impactful trade-offs go to the owner before merging: a C/native build or new toolchain, a
  non-permissive license, network, process or filesystem access pulled into the core, a large tree (about 30+ new
  crates) or big binary-size jump, an unmaintained or single-maintainer critical crate, or contradicting an accepted
  ADR.
- **Rule (ADR-002):** the core's own code uses no IO, terminal or network crate.
- **Rule (ADR-009):** `ctxm` is one binary that needs no `git` or libgit2 installed at run time; no code calls the
  `git` binary (including `git merge-file`).

## Toolchains
Rust from the first task; Node arrives with the first web UI task. Both come from the flake (ADR-002).
The released binary is built by the flake against musl and linked statically, the web UI and libgit2 inside
(TSK-021, `../development/packaging/README.md`); development builds stay glibc builds through `scripts/`.

See `ports-and-adapters.md`, `modes.md`, `../development/rust-workspace.md`.
