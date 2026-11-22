---
covers: [Cargo.toml, Cargo.lock, nix/product.nix, web/package.json, docs/api/openapi.yaml, tests/e2e/tests/cli.rs, tests/e2e/release/scenarios.sh, docs/packaging.md]
reviewed: 2026-11-22
---
# Versions: the files that carry the program version

The program version (SemVer) sits in several files, and the API contract has a version of its own. The flake's outputs
and the notices: `README.md`.

The program version (SemVer) is written in these files; a release task changes all of them and nothing else:
`Cargo.toml` (`[workspace.package] version`; `nix/product.nix` reads it for the binary and the archive name),
`Cargo.lock` (workspace crates' `version` lines, rewritten by cargo), `web/package.json` and `web/package-lock.json`
(top and `packages.""`; `nix/product.nix` reads it for `webDist`), `tests/e2e/tests/cli.rs` and
`tests/e2e/release/scenarios.sh` (expect `ctxm <version>`), and the "Size (<version>, x86_64)" line of
`docs/packaging.md`. A forgotten file fails a test or the release scenarios, not the build. Test data that only holds a
version string stays.
- `info.version` in `docs/api/openapi.yaml` versions the API contract on its own: `0.1.0` in 0.1 and 0.2, `0.2.0` in 0.3
  (TSK-072: compose with a follow flag per source, description saves), `0.3.0` in 0.4 (TSK-084: read a template for
  editing, create and save a template; owner-approved), `0.4.0` in 0.5 (TSK-108: the JSON merge types and
  invalid-JSON warning words), `0.5.0` since 0.6 (TSK-131: list and template answers say what a template inherits
  from), `0.6.0` since 0.7 (TSK-162: several templates, own layer and draft preview); raised by the task that changes
  the contract.
  `scripts/check-api.sh` does not compare it with the program's.
- The "Size" line of `docs/packaging.md` is measured, not guessed: `nix build .#ctxm`, then
  `stat -L -c %s result/bin/ctxm`. The source archive is the flake output `release-source` (not `source`):
  `nix build .#release-source` gives `ctxm-<version>-source.tar.gz`.
