---
covers: [flake.nix, flake.lock, .envrc, scripts/lib/common.sh, scripts/lib/web.sh]
reviewed: 2026-11-20
---
# The flake and the dev shell

What `flake.nix` pins, the tools of the dev shell and why, the variables it sets, and how it is updated; the rule is `.claude/rules/nix.md`.

## What is pinned
- One input, `nixpkgs` on the release channel `nixos-26.05`, locked in `flake.lock`. No non-flake input exists, so no
  tool needs a matched version.
- Platforms: `x86_64-linux` and `aarch64-linux`. Only x86_64 is built and checked (`../development/packaging/README.md`).
- The web UI's npm packages are fetched by Nix from `web/package-lock.json` (`../development/web-toolchain.md`).

## The dev shell
| Tool | Why |
|---|---|
| `cargo`, `rustc`, `clippy`, `rustfmt` | the Rust workspace |
| `cargo-about` | `THIRD-PARTY-NOTICES` |
| `shellcheck` | the scripts |
| `git` | "3-way merges and the library repository" (the flake's comment); the product itself never calls it (ADR-009) |
| `vacuum-go` | validates `docs/api/openapi.yaml` (`scripts/check-api.sh`) |
| `nodejs`, `biome` | Vite, svelte-check, Vitest; web lint and format |

Variables: `CTXM_DEVSHELL=1` (scripts re-enter the shell unless it is set), `CTXM_WEB_NODE_MODULES` (the store's
`node_modules`), `CTXM_WEB_LOCK_SHA256` (notices a lock changed after the shell was entered),
`CTXM_MUSL_COPYRIGHT` (for the notices), `RUST_SRC_PATH`.

## Updating
`nix flake update` in a change of its own, then `scripts/check.sh`; a commit that edits `flake.nix` carries its
`flake.lock`. A new tool or a version bump is the owner's decision. Nix sees tracked files only: `git add` a new file
before a step that needs it (`../development/web-gotchas.md`).

## Setup
`docs/setup.md`: Nix with flakes, then any script; `.envrc` (`use flake`) is optional for direnv. The real-browser check (milestones only) uses `google-chrome` from the host, which the flake does not provide: `../web-ui/checks/browser-check.md`.
