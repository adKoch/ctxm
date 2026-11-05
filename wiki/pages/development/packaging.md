---
covers: [flake.nix, Cargo.toml, web/package.json, docs/api/openapi.yaml, THIRD-PARTY-NOTICES, scripts/notices.sh, scripts/check-notices.sh, scripts/lib/notices.sh, scripts/notices/**, docs/packaging.md]
reviewed: 2026-10-31
---
# Packaging and third-party notices

Set up in TSK-021. What is built and how it was checked: `docs/packaging.md`; scripts: `docs/scripts.md`.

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

## Versions
The program version (SemVer) is written in these files; a release task changes all of them and nothing else:
`Cargo.toml` (`[workspace.package] version`; `flake.nix` reads it for the binary and the archive name),
`Cargo.lock` (workspace crates' `version` lines, rewritten by cargo), `web/package.json` and `web/package-lock.json`
(top and `packages.""`; `flake.nix` reads it for `webDist`), `tests/e2e/tests/cli.rs` and
`tests/e2e/release/scenarios.sh` (expect `ctxm <version>`), and the "Size (<version>, x86_64)" line of
`docs/packaging.md`. A forgotten file fails a test or the release scenarios, not the build. Test data that only holds a
version string stays.
- `info.version` in `docs/api/openapi.yaml` versions the API contract on its own: `0.1.0` in 0.1 and 0.2, `0.2.0` in 0.3
  (TSK-072: compose with a follow flag per source, description saves), `0.3.0` since 0.4 (TSK-084: read a template
  for editing, create and save a template; owner-approved); raised by the task that changes the
  contract. `scripts/check-api.sh` does not compare it with the program's.

## Gotchas met
Refused words in agent shells, notices gone stale through a merge, missing host tools, a clean-system run, the
xdiff and wildmatch notices: `packaging-gotchas.md`.

What this serves: ADR-009 (one binary, no `git` or libgit2 at run time; its rule is in
`../architecture/workspace.md`) and ADR-013 decision 3 (notices with every binary, the LGPL settled).

See `scripts.md`, `web-toolchain.md`, `../architecture/workspace.md`.
