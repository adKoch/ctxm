# Releases

`ctxm` ships statically linked Linux binaries (`x86_64-linux` and native `aarch64-linux`, musl, web UI embedded)
together with the LGPL 2.1 corresponding source archive (`docs/packaging.md`), `SHA256SUMS`, and release notes from
`CHANGELOG.md`.

## Preparing and publishing locally

`scripts/release.sh` prepares a release from an existing git tag `v<major>.<minor>.<patch>` (or a release candidate
`v<major>.<minor>.<patch>-rc.<n>`), and publishes it to GitHub with `gh`:

```sh
scripts/release.sh v0.9.0 --skip-checks                   # prepare current host arch quickly (.cache/release/v0.9.0/)
scripts/release.sh v0.9.0 --with-source                   # prepare with checks at the tag and LGPL source archive
scripts/release.sh v0.9.0 --publish --with-source         # prepare, check, and publish via gh (needs `gh auth login`)
scripts/release.sh v0.9.0 --publish-from dist             # compute SHA256SUMS over dist/*.tar.gz and publish via gh
```

What each step does (any failure stops the run before publishing):
1. **Tag validation (`scripts/lib/release-notes.mjs version`):** Verifies the tag exists in git and matches
   `v<major>.<minor>.<patch>[-rc.<n>]`, deriving `<version>`, `<base_version>`, and `<prerelease>`.
2. **Release notes (`scripts/lib/release-notes.mjs notes`):** Extracts the `## <base_version>` section from this
   checkout's `CHANGELOG.md` into `notes.md`. A missing or empty section fails the run.
3. **Source export & version check:** Exports the tag's files with `git archive` and checks that
   `nix eval --raw "path:<source>#ctxm.version"` equals `<base_version>`.
4. **Checks at the tag:** Unless `--skip-checks` is passed, checks out the tag in a detached git worktree and runs its
   own `scripts/check.sh` in the tag's dev shell. `--publish` refuses `--skip-checks`.
5. **Binary archive:** Builds `path:<source>#ctxm` for the host architecture (`x86_64` or `aarch64`), verifies
   `ctxm --version` prints `ctxm <base_version>`, and packs `ctxm-<version>-<arch>-linux.tar.gz` containing
   `ctxm-<version>-<arch>-linux/{ctxm,LICENSE,THIRD-PARTY-NOTICES}` with deterministic tar flags and `gzip -n`.
6. **LGPL source archive (`--with-source`):** Builds `path:<source>#release-source` and writes
   `ctxm-<version>-source.tar.gz`.
7. **Checksums:** Writes `SHA256SUMS` over all `*.tar.gz` files in the output folder (`LC_ALL=C`).
8. **Publish (`--publish` or `--publish-from <DIR>`):** Runs `gh release create "$TAG"` with `--verify-tag`,
   `--title "ctxm $VERSION"`, `--notes-file`, `--prerelease` for `-rc` tags, and `--latest` or `--latest=false`
   decided by `scripts/lib/release-notes.mjs latest` so an older tag or `-rc` never steals `latest`.

If a prepare run fails before the archives and `SHA256SUMS` finish, partial outputs are removed. `--out DIR` writes to
`DIR` instead of `.cache/release/<tag>/`.

### Verifying an archive

```sh
cd .cache/release/v0.9.0 && sha256sum -c SHA256SUMS
tar -xzf ctxm-0.9.0-x86_64-linux.tar.gz && ./ctxm-0.9.0-x86_64-linux/ctxm --version
```

## GitHub Actions workflow

`.github/workflows/release.yml` runs on every pushed `v*` tag and via `workflow_dispatch` (with a `tag` input for
re-publishing or publishing an existing tag):

| Job | Runner | Does |
|---|---|---|
| `build-x86_64` | `ubuntu-latest` | Runs `scripts/release.sh "$TAG" --with-source --out dist` (full checks, `x86_64-linux` binary archive, LGPL source archive, `notes.md`) and uploads `dist/*.tar.gz` + `dist/notes.md`. |
| `build-aarch64` | `ubuntu-24.04-arm` | Runs `scripts/release.sh "$TAG" --skip-checks --out dist` (native `aarch64-linux` binary archive, verified natively via `ctxm --version`) and uploads `dist/*.tar.gz`. |
| `publish` | `ubuntu-latest` | Downloads both artifacts into one `dist/` folder and runs `scripts/release.sh "$TAG" --publish-from dist` with `GH_TOKEN: ${{ github.token }}`. |

The workflow uses only `permissions: contents: write` and `GITHUB_TOKEN`; no external secrets are required. Concurrency
is grouped by `release-${{ inputs.tag || github.ref_name }}`.
