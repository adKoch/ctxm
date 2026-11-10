---
covers: [flake.nix, Cargo.toml, web/package.json, docs/api/openapi.yaml, THIRD-PARTY-NOTICES, scripts/notices.sh, scripts/check-notices.sh, scripts/lib/notices.sh, scripts/notices/**, scripts/install.sh, docs/packaging.md]
reviewed: 2026-11-10
---
# Packaging and third-party notices

Packaging and the third-party notices were set up in TSK-021. What is built and how it was checked: `docs/packaging.md`; scripts: `docs/scripts.md`.

## The flake's outputs
- `packages.default` (= `ctxm`): `pkgsStatic.rustPlatform.buildRustPackage`, a musl `static-pie` binary of the
  `ctxm-cli` package only, from a fileset of the Rust sources; `doCheck = false` (tests run in `scripts/test.sh`).
  Symbols stripped (`stripAllList`). Declared for x86_64 and aarch64 Linux; only x86_64 is built and checked,
  aarch64 is untested. The musl toolchain comes from the binary cache; a full build takes about a minute after the
  crates are fetched.
- `webDist`: `vite build` in the sandbox, `node_modules` made a folder of links to the same `webNodeModules` the dev
  shell uses (Vite writes into it). Copied to `web/dist` in `postPatch`, where `crates/server/build.rs` embeds it.
- `packages.release-source`: the LGPL 2.1 source archive (section 6(a) when in the binary's bundle, 6(d) when on
  its download page): the source tree, `web/dist`, the crates from `ctxm.cargoDeps` (copied with `-L`: the vendor
  folder is links into the store) and a `.cargo/config.toml` that points cargo at `vendor/`. Its vendored crates
  carry `"files": {}` checksums, so a changed file builds.
- `THIRD-PARTY-NOTICES` is part of the binary's source: a notices change rebuilds the binary.
- `apps.default` (TSK-110): `nix run .#` runs `ctxm` (`lib.getExe`, from `mainProgram`).

## Install (TSK-110)
`scripts/install.sh [folder]` copies `nix build .#ctxm`'s binary (`--no-link`: no `result` link left) into the
folder under a temporary name, runs `--version` on it, then `mv`s it over `ctxm`: a failed build or a broken binary
leaves the old one and creates no folder (TSK-116). `type -P ctxm` tells which `ctxm` runs by name; when another
file does, the script names it (`-ef`: a link to the installed one is not another, TSK-118). Its notices: the
checkout's `LICENSE` and `THIRD-PARTY-NOTICES`. `nix profile add .#ctxm` names the entry `ctxm`; `.#` alone names it
after the checkout folder. How to use each: `docs/packaging.md`, "Install".

## Notices
- `scripts/lib/notices.sh` runs `cargo about generate --frozen --fail --format json` on `crates/cli/Cargo.toml`
  (offline; build and dev dependencies and the workspace's own crates left out), then `render.mjs` writes the file.
  `render.mjs` finds libgit2's `COPYING`/`AUTHORS` and zlib's `LICENSE` in the `libgit2-sys` and `libz-sys` crate
  folders, musl's `COPYRIGHT` through the dev shell's `CTXM_MUSL_COPYRIGHT` (from `pkgsStatic.musl.src`), the
  npm license files through `CTXM_WEB_NODE_MODULES`.
- The check regenerates into `.cache/notices/` and compares; any byte differing fails. Generation takes seconds.
- `about.toml` lists the accepted licenses in preference order: cargo-about picks the first one a crate offers.
  A crate under an unlisted license fails the check; such a license is an owner decision (ADR-012), not a list edit.
- An npm package without a license file gets the standard MIT text with its `author` (two Svelte compiler
  dependencies); any other license without a file fails. The Geist fonts are npm packages too (TSK-068): their OFL
  1.1 text comes from their `LICENSE`.
- The Rust standard library has no license files in the toolchain: its part is static text,
  `scripts/notices/rust-std.txt`.

## The files that carry the version
Which files a release task changes, and the API contract's own version: `versions.md`.

## Gotchas met
Refused words in agent shells, notices gone stale through a merge, missing host tools, a clean-system run, the
xdiff and wildmatch notices: `gotchas.md`.

What this serves: ADR-009 (one binary, no `git` or libgit2 at run time; its rule is in
`../../architecture/workspace.md`) and ADR-013 decision 3 (notices with every binary, the LGPL settled).

See `../scripts.md`, `../web-toolchain.md`, `../../architecture/workspace.md`.
