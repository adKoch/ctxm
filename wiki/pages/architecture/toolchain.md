---
covers: [flake.nix, flake.lock, .envrc, scripts/lib/common.sh, scripts/lib/web.sh]
reviewed: 2026-11-20
---
# The flake and the dev shells

What `flake.nix` pins, each dev shell's tools and variables, and how a pin is updated; the rule is `.claude/rules/nix.md`.

## What is pinned
- `nixpkgs` on the release channel `nixos-26.05`: every tool.
- Two non-flake inputs (`flake = false`), locked by commit and content hash: the dependency audit's
  advisory data (REQ-012). Neither has releases to match to a tool: each is its default branch.
  - `advisories-rustsec` (`github:rustsec/advisory-db`, 2 MB): read by `cargo-audit`.
  - `advisories-github` (`github:github/advisory-database`, 800 MB): read by `osv-scanner` through `npmAdvisories`.
- Platforms: `x86_64-linux` and `aarch64-linux`. Only x86_64 is built and checked
  (`../development/packaging/README.md`); the binary cache has the audit tools and Chromium for both.
- The web UI's npm packages are fetched by Nix from `web/package-lock.json` (`../development/web/README.md`).

## The default shell
| Tool | Why |
|---|---|
| `cargo`, `rustc`, `clippy`, `rustfmt` | the Rust workspace |
| `cargo-about` | `THIRD-PARTY-NOTICES` |
| `shellcheck` | the scripts |
| `git` | 3-way merges and the library repository; the product itself never calls it (ADR-009) |
| `vacuum-go` | validates `docs/api/openapi.yaml` (`scripts/check-api.sh`) |
| `nodejs`, `biome` | Vite, svelte-check, Vitest; web lint and format |

Variables: `CTXM_DEVSHELL=1` (scripts re-enter the shell unless it is set), `CTXM_WEB_NODE_MODULES` (the store's
`node_modules`), `CTXM_WEB_LOCK_SHA256` (notices a lock changed after the shell was entered),
`CTXM_MUSL_COPYRIGHT` (for the notices), `RUST_SRC_PATH`.

## Shells for large downloads
- **Rule (REQ-012; owner, 2026-11-20, plan v0.8 D1):** Chromium and the advisory data stay out of the default shell,
  so `nix develop` and `scripts/check.sh` never fetch them.

Nix fetches an input only when an evaluated output reads it. Each shell here is `default.overrideAttrs`: the default
shell plus what one script needs, entered with `nix develop .#<name>`.
- `audit`: `cargo-audit` 0.22.1 for `Cargo.lock` and `osv-scanner` 2.3.3 for `web/package-lock.json`, both offline.
  `CTXM_RUSTSEC_ADVISORIES` is the RustSec tree (`--db`), `CTXM_NPM_ADVISORIES` osv-scanner's database
  (`--local-db-path`); each has a `_DAY`, its pinned commit's day as the lock records it.
- `browser`: `chromium` 155.0.8059.39 (a 1.9 GB closure) for the real-browser check, whose drivers still start the
  host's `google-chrome` (`../web-ui/checks/browser-check.md`). `CTXM_CHROMIUM` is its path; it is off `PATH`, so
  a driver starts this browser or none.

`npmAdvisories` builds osv-scanner's database: every advisory under `advisories/` naming an npm package, zipped
unchanged as `osv-scanner/npm/all.zip` (12 MB, about 20 s). A non-JSON file or an empty selection fails
the build. `jq` and `zip` only build it; no shell has them.

### Adding a shell
`browser` is the smallest example: one attribute beside `audit`.
- Its `CTXM_…` variable carries what its script needs; the script enters the shell unless the variable is set (nix
  rule 6). Name a tool by path when the host's must never be picked.
- A data input is `flake = false`, with a comment naming its reader, and is read only inside its shell.
- Must not change: `default`'s packages and variables, and `parts` (the product). Check: the `drvPath` of
  `devShells.<system>.default` and `packages.<system>.ctxm` (`nix eval --raw`) is the same before and after.

## Updating
`nix flake update` in a change of its own, then `scripts/check.sh`; a commit that edits `flake.nix` carries its
`flake.lock`. A new tool or a version bump is the owner's decision. Nix sees tracked files only: `git add` a new file
before a step that needs it (`../development/web/gotchas.md`).

The advisory data alone: `nix flake update advisories-rustsec advisories-github`, a change of its own. Nix
refuses an input whose content differs from its locked hash.

## Setup
`docs/setup.md`: Nix with flakes, then any script; `.envrc` (`use flake`) is optional for direnv and loads only the
default shell.
