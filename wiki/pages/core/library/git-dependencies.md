---
covers: [Cargo.toml, crates/library-git/Cargo.toml]
reviewed: 2026-11-29
---
# The git adapter's dependencies

How `crates/library-git` (`git-library-adapter.md`) links git and what that brings in.

- `git2` uses `vendored-libgit2` with default features off (no HTTPS/SSH); `libz-sys` has its `static` feature on,
  so zlib is always linked statically.
- `idna_adapter` is pinned to `~1.1` in `[workspace.dependencies]` (ADR-013) and named by `ctxm-library-git` so the
  pin takes effect. It drops the ICU4X chain: the adapter adds 23 `+name` lines to `Cargo.lock` against main, not 39.
  1.1 keeps full non-ASCII hostname (UTS 46) handling through smaller unicode-rs crates; `=1.0.0` would be
  ASCII-only. No hostname is processed offline anyway. Lift the pin when `url` needs 1.2.
- Licenses: `libgit2-sys` says "MIT OR Apache-2.0" in Cargo metadata, but the vendored C is GPLv2 with a linking
  exception, plus xdiff (LGPL-2.1+), PCRE2 (BSD), zlib, sha1dc and llhttp (MIT). Cargo license tools do not see this.
  How the notices name them: `../../development/packaging/README.md`.
