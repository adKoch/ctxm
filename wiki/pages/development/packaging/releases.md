---
covers: [scripts/release.sh, scripts/lib/release.sh, scripts/lib/release-notes.mjs, docs/release.md, CHANGELOG.md, .github/workflows/release.yml]
reviewed: 2026-12-14
---
# GitHub Releases

`scripts/release.sh` and `.github/workflows/release.yml` build native `x86_64-linux` and `aarch64-linux` static
archives, pack `LICENSE` and `THIRD-PARTY-NOTICES` with each binary, build the LGPL 2.1 source archive, and publish
the release via `gh` (`docs/release.md`).

## Reading order
1. `docs/release.md`: local commands, step-by-step behaviour, and the three-job GitHub Actions workflow.
2. `scripts/release.sh`: argument parsing, mode validation (`prepare`, `--publish`, `--publish-from`), and
   orchestration.
3. `scripts/lib/release.sh`: step helpers (tag verification, detached worktree `scripts/check.sh`, host-arch `nix build`
   of `#ctxm` and optional `#release-source`, deterministic tarball packing, `SHA256SUMS`, and `gh release create`).
4. `scripts/lib/release-notes.mjs`: pure Node CLI (`version`, `notes`, `latest`) with no extra dependencies; parses
   `v<major>.<minor>.<patch>[-rc.<n>]`, extracts `## <base_version>` from `CHANGELOG.md`, and decides whether a tag is
   the highest non-prerelease SemVer tag so older tags or `-rc` candidates never steal GitHub's `latest` flag.
5. `.github/workflows/release.yml`: `build-x86_64` (`ubuntu-latest`, checks + `--with-source`), `build-aarch64`
   (`ubuntu-24.04-arm`, native build with `--skip-checks`), and `publish` combining both artifacts via `--publish-from`.

## Extending
To add another target platform:
- Add its system to `systems` in `flake.nix` and verify `nix build .#ctxm` builds statically on that runner.
- Allow its `uname -m` value in `host_architecture` (`scripts/lib/release.sh`).
- Add a parallel `build-<arch>` job in `.github/workflows/release.yml` uploading `dist/*.tar.gz` under `release-<arch>`
  and add that job to `publish.needs`.
- Keep `scripts/lib/tests/release-notes.test.mjs` and `scripts/lib/tests/release.test.mjs` green via `scripts/test.sh`.
