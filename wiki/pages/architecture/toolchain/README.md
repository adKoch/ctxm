---
covers: [flake.nix, flake.lock, nix/**, .envrc, scripts/lib/common.sh, scripts/lib/web.sh, scripts/lib/budget.sh]
reviewed: 2026-11-29
---
# The flake and the dev shells

What `flake.nix` pins, the files of `nix/` it reads, the default dev shell's tools and variables, and where a pin is
updated (`updating.md`); the rule is `.claude/rules/nix.md`.

| Item | What it covers |
|---|---|
| `shells.md` | The `audit` and `browser` shells, what they hold and download and when |
| `adding-to-the-flake.md` | Where a new tool, a named shell or a flake input goes |
| `npm-advisories.md` | How the npm advisory database is built from the advisory data, and what its build refuses |
| `updating.md` | Updating the tools and the advisory data, which script enters which shell, direnv and setup |
| `default-shell-check.md` | How `scripts/check-default-shell.sh` keeps them out of the default shell, what it does not see |
| `nix-hand-over.md` | What `flake.nix` hands each file of `nix/`, and what must not change there |

## What is pinned
- `nixpkgs` on the release channel `nixos-26.05`: every tool, at the version that revision carries.
- Two non-flake inputs (`flake = false`), each its default branch, locked by commit and content hash: the
  dependency audit's advisory data (REQ-012), read only in the `audit` shell (`shells.md`).
  - `advisories-rustsec` (`github:rustsec/advisory-db`, 2 MB): read by `cargo-audit`.
  - `advisories-github` (`github:github/advisory-database`): read by `osv-scanner` through `npmAdvisories`. An
    800 MB download, 3.3 GB in the store; each refresh adds a copy until a garbage collection.
- Platforms: `x86_64-linux`, `aarch64-linux`; only x86_64 is built and checked
  (`../../development/packaging/README.md`).
- The web UI's npm packages are fetched by Nix from `web/package-lock.json` (`../../development/web/README.md`).

## The files
`flake.nix` holds the inputs and outputs, importing each part by name. A part is
`{ what the flake hands it }: pkgs: …`, under 200 lines.
- `nix/product.nix`: the released `ctxm`, the web UI's packages and build, musl's notice, the source archive.
- `nix/advisories.nix`: the advisory data as each tool reads it.
- `nix/default-shell.nix`: the default shell.
- `nix/named-shells.nix`: `audit` and `browser`.

Where a new tool, shell or input goes: `adding-to-the-flake.md`. What each part is handed
and what must not change: `default-shell-check.md`, "Beside the check".

## The default shell
| Tool | Why |
|---|---|
| `cargo`, `rustc`, `clippy`, `rustfmt` | the Rust workspace |
| `cargo-about` | `THIRD-PARTY-NOTICES` |
| `shellcheck` | the scripts |
| `git` | 3-way merges, the library repository, the refresh; the product itself never calls it (ADR-009) |
| `vacuum-go` | validates `docs/api/openapi.yaml` (`scripts/check-api.sh`) |
| `nodejs`, `biome` | Vite, svelte-check, Vitest; web lint and format |
| `coreutils` | the time budgets' `timeout`, `tail`, `env`, `sleep` (`../../development/script-budgets/how-it-works.md`) |
| `jq` | the advisory refresh (`scripts/update-advisories.sh`); the metrics collector and the library's check will read JSON with it |

Every shell also has `mkShell`'s bash, findutils, grep, sed.

Variables: `CTXM_DEVSHELL=1` (scripts re-enter the shell unless it is set), `CTXM_WEB_NODE_MODULES` (the store's
`node_modules`), `CTXM_WEB_LOCK_SHA256` (notices a lock changed after the shell was entered), `CTXM_MUSL_COPYRIGHT` (for
the notices), `RUST_SRC_PATH`, `CTXM_SETPRIV` and `CTXM_SCRIPT` (util-linux programs by path, off `PATH`; `shells.md`):
`CTXM_SETPRIV` for the browser check, which starts the browser and its servers by it, and `CTXM_SCRIPT`, read by the
terminal tests (`scripts/lib/tests/terminal.mjs`) and the colour probe, which refuse any other path.
