# Scripts

Every script works from a plain host shell (it re-enters `nix develop`; `install.sh` needs only `nix build`) and
from inside the dev shell.
Logs and scratch files go to `.cache/` (ignored by git).

| Script | Does |
|---|---|
| `scripts/build.sh` | the web UI into `web/dist/` (`vite build`, then a check of the page against the server's CSP), then `cargo build` of the workspace |
| `scripts/test.sh` | unit tests and golden vectors (`cargo test`; vectors: `tests/vectors/README.md`), then the web UI's tests (`vitest run`) |
| `scripts/lint.sh` | shellcheck on scripts; `cargo fmt --check` and clippy with warnings as errors; for `web/`: `biome ci` (format and lint), `svelte-check` (type check, warnings fail) and no HTML rendering of text |
| `scripts/format.sh` | `cargo fmt` and `biome check --write` (in `web/`) in place |
| `scripts/check-wiki.sh` | the wiki's limits, front matter and READMEs (`wiki/guidelines.md`) and that every page opens with a one-sentence summary under its title; any of these failing fails the check |
| `scripts/check-api.sh` | validates the API contract `docs/api/openapi.yaml` as OpenAPI 3.x with vacuum (rules `docs/api/ruleset.yaml`, offline; warnings fail too) |
| `scripts/notices.sh` | writes `THIRD-PARTY-NOTICES`: `cargo-about` for the crates, then `scripts/notices/render.mjs` for libgit2, zlib, musl, the Rust standard library and the web UI's npm packages; run it after a dependency changes (`packaging.md`) |
| `scripts/check-notices.sh` | fails when `THIRD-PARTY-NOTICES` differs from what `scripts/notices.sh` writes from the locks: a dependency without its notice, a hand edit, or a crate license `scripts/notices/about.toml` does not accept |
| `scripts/check.sh` | the minimal tier: the steps above except `format.sh` and `notices.sh`, one log per step in `.cache/check/` |
| `scripts/install.sh [folder]` | builds the release binary (`nix build .#ctxm`) and puts `ctxm` in the folder (default `~/.local/bin`), replacing an older one; says whether the folder is on the `PATH`; `--help` / `-h` prints the usage (`packaging.md`) |

The release binary is built by `nix build`; `scripts/install.sh` calls it and needs only Nix, not the dev shell
(`packaging.md`).
The web steps link `web/node_modules/` to the packages the dev shell built from `web/package-lock.json`; npm never
installs anything (`web-ui.md`).
