---
covers: [Cargo.toml, crates/*/Cargo.toml, scripts/notices/about.toml]
reviewed: 2026-11-22
---
# Accepted crates

The Rust crates the workspace depends on, why, with which features, and who decides on a new one (the owner, `CLAUDE.md`; ADR-013).

| Crate | Purpose | Features, used by |
|---|---|---|
| `clap` | command line | `derive`; `cli` |
| `git2` | the git library adapter, no `git` binary (ADR-009) | `vendored-libgit2`, no default features (no HTTPS, SSH, OpenSSL); `cli` (reads a project's git status), `library-git` |
| `libz-sys` | links zlib statically whatever the host has; at least 1.1.33 (advisory floor, `../security/dependencies.md`) | `static`; `library-git` |
| `idna_adapter` | pinned `~1.1` only, so the ICU4X crate chain of 1.2 stays out (ADR-013) | `library-git` |
| `diffy` | line 3-way merge | default; `core`. Pulls in `nu-ansi-term`, never called |
| `pulldown-cmark` | Markdown sections; at least 0.13.6 (advisory floor, `../security/dependencies.md`) | no default features; `core` |
| `toml`, `toml_edit` | read TOML; edit it keeping comments | `toml` in `core`; `toml_edit` in `core` and `cli` |
| `minijinja` | `.j2` rendering | `builtins`, `serde`, no defaults; `core` |
| `serde`, `serde_json` | records (`core`, `server`) and API bodies (`server`) | `derive` |
| `sha2` | plan identifiers | no default features; `core` |
| `axum`, `tokio` | the local server | axum `http1`, `json`, `query`, `tokio`; tokio `rt`, `net`; `server` |
| `base64` | binary content in API bodies | `server` |
| `getrandom` | token and nonce from the OS | `server` |
| `tempfile`, `serde_norway` | temporary folders; reading the contract's YAML | dev only |

The core's own code calls no IO, terminal or process API.

## What is heavy, who decides
- **Rule (`CLAUDE.md` Security; network-security rule 12; nix rule 3):** any agent may propose a dependency; every
  new one is the owner's decision, never settled inside an item. ADR-012's "the reviewer decides" is superseded
  (owner, 2026-11-22). The proposal should flag what makes it heavy: a C or native build or new toolchain, a
  non-permissive licence, network, process or filesystem access in the core, a large tree (about 30 or more new
  crates) or a big binary-size jump, an unmaintained or single-maintainer critical crate, or a contradiction of an
  accepted ADR.
- `git2` with vendored libgit2 is the one accepted C build; the owner chose it with the `idna_adapter` pin (ADR-013).
- Crates come from crates.io only; versions are set once in the root `Cargo.toml`'s `[workspace.dependencies]`, and a
  member says `.workspace = true`. Default features are off unless needed.
- Allowed licences, notices and the audit gap: `../security/dependencies.md`. npm packages:
  `../development/web/README.md`.

See `workspace.md`.
