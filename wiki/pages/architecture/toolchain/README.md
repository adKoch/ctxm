---
covers: [flake.nix, flake.lock, nix/**, .envrc, scripts/lib/common.sh, scripts/lib/web.sh, scripts/lib/budget.sh]
reviewed: 2026-11-21
---
# The flake and the dev shells

What `flake.nix` pins, the files of `nix/` it reads, the default dev shell's tools and variables, and how a pin is
updated; the rule is `.claude/rules/nix.md`.

| Item | What it covers |
|---|---|
| `shells.md` | The `audit` and `browser` shells, what they download and when, the npm advisory data, adding a tool, a shell or an input |
| `default-shell-check.md` | How `scripts/check-default-shell.sh` keeps them out of the default shell, what it does not see, what each file is handed |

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
- `nix/advisories.nix`: the advisory data as each tool reads it, with its day.
- `nix/default-shell.nix`: the default shell.
- `nix/named-shells.nix`: `audit` and `browser`.

Where a new tool, shell or input goes: `shells.md`, "Adding a tool, a shell or an input". What each part is handed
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
| `jq` | the metrics collector, the library's check, the refresh |

Every shell also has `mkShell`'s bash, findutils, grep, sed.

Variables: `CTXM_DEVSHELL=1` (scripts re-enter the shell unless it is set), `CTXM_WEB_NODE_MODULES` (the store's
`node_modules`), `CTXM_WEB_LOCK_SHA256` (notices a lock changed after the shell was entered),
`CTXM_MUSL_COPYRIGHT` (for the notices), `RUST_SRC_PATH`, `CTXM_SETPRIV` and `CTXM_SCRIPT` (util-linux
programs by path, off `PATH`).

## Updating
Tools: `nix flake update nixpkgs` in a change of its own (a plain `nix flake update` moves the advisory pins too),
then `scripts/check.sh`, which enters only the default shell, and the scripts entering the others. A commit that
edits `flake.nix` carries its `flake.lock`. A new tool or a version bump is the owner's decision. Nix sees tracked
files only: `git add` a new file before a step that needs it (`../../development/web/gotchas.md`).

The advisory data alone: `nix flake update advisories-rustsec advisories-github`, a change of its own. Nix
refuses an input whose content differs from its locked hash.

## Setup
`docs/setup.md`: Nix with flakes, then any script; `.envrc` (`use flake`) is optional for direnv and loads only the
default shell. `use flake` watches only `flake.nix` and `flake.lock`; `.envrc` adds `nix/*.nix`, before it for
nix-direnv's cache, since a script in a stale shell runs on without a sign (`ensure_devshell` returns at
`CTXM_DEVSHELL=1`).
