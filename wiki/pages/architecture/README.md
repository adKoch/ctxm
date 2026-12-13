---
covers: [crates/**, flake.nix]
reviewed: 2026-12-13
---
# Architecture

Cross-cutting design of `ctxm`, a hexagonal Rust workspace (ADR-002): how the crates fit together, what they depend on,
how errors and shared words cross them, and how the Nix flake builds and checks them. Product areas have their own
folders.

## How it works and boundaries
`core` sits at the center with zero workspace dependencies and no IO, terminal or network crates (ADR-002). Two adapter
crates implement its ports: `library-git` (`git2` over the git-backed library) and `project-fs` (std-only project
files on disk). `server` (axum REST API + embedded `web/dist/`) depends on `core` and both adapters; `cli` (clap)
depends on `core`, both adapters and `server` to run `ctxm serve`. No adapter depends on another, and `web/` talks to
`server` only through the REST API (`workspace.md`, `ports-and-adapters.md`).

## Key invariants and flows
- **Single static binary (ADR-009):** release builds link statically against musl with `libgit2` and `web/dist/`
  embedded; no code calls the `git` binary at runtime.
- **Shared fixed words:** protocol/porcelain/API enums originate in `crates/core/src/words.rs` and are verified across
  CLI, OpenAPI and web UI (`shared-words/README.md`).
- **All-or-nothing writes:** `project-fs` stages writes and rolls back on refusal (`project-fs-adapter.md`).
- **Local-first execution (ADR-002):** apply, update and status always run where the project lives.

## Design rationale and gotchas
See `../owner/design-rationale.md` for why hexagonal Rust, embedded Svelte and offline advisories were chosen over
alternatives. Known gotchas:
- The default dev shell must stay light: Chromium and the offline advisory databases live in separate flake shells
  (`toolchain/shells.md`, `toolchain/default-shell-check.md`).
- `util-linuxMinimal` (`setpriv`, `script`) is exposed by store path only, never on `PATH`, so it does not shadow host
  setuid binaries (`toolchain/README.md`).
- The hidden-character check scans code, `wiki/` and `docs/` (`../development/wiki-pages/checks.md`).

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
