# Scripts

Every script works from a plain host shell (it re-enters `nix develop`) and from inside the dev shell.
Logs and scratch files go to `.cache/` (ignored by git).

| Script | Does |
|---|---|
| `scripts/build.sh` | `cargo build` of the workspace |
| `scripts/test.sh` | unit tests and golden vectors (`cargo test`; vectors: `tests/vectors/README.md`) |
| `scripts/lint.sh` | shellcheck on scripts; `cargo fmt --check` and clippy with warnings as errors |
| `scripts/format.sh` | `cargo fmt` in place |
| `scripts/check-wiki.sh` | the wiki's limits, front matter and READMEs (`wiki/guidelines.md`) |
| `scripts/check-api.sh` | validates the API contract `docs/api/openapi.yaml` as OpenAPI 3.x with vacuum (rules `docs/api/ruleset.yaml`, offline; warnings fail too) |
| `scripts/check.sh` | the minimal tier: all of the above, one log per step in `.cache/check/` |
