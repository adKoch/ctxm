---
covers: [scripts/install.sh, flake.nix, nix/**, docs/packaging.md]
reviewed: 2026-11-22
---
# Installing ctxm

`scripts/install.sh` puts the built `ctxm` in a folder and never leaves a broken or half-made install
(TSK-110, TSK-116, TSK-118); the flake's outputs are in `README.md`.

`scripts/install.sh [folder]` copies `nix build .#ctxm`'s binary (`--no-link`: no `result` link left) into the
folder under a temporary name, runs `--version` on it, then `mv`s it over `ctxm`: a failed build or a broken binary
leaves the old one and creates no folder (TSK-116). `type -P ctxm` tells which `ctxm` runs by name; when another
file does, the script names it (`-ef`: a link to the installed one is not another, TSK-118). Its notices: the
checkout's `LICENSE` and `THIRD-PARTY-NOTICES`. Arguments are checked before the build (TSK-123): `--help` / `-h`
prints the usage (exit 0), any other argument starting with `-` (also `--` and a bare `-`) exits 1 naming it;
neither builds nor creates a folder, so an option is never taken as the folder (a folder named `-x` is given as
`./-x`). To check this in seconds without Nix, run the options in an empty temp folder: `ls -A` afterwards shows
nothing new.

`nix profile add .#ctxm` names the entry `ctxm`; `.#` alone names it after the checkout folder.
How to use each: `docs/packaging.md`, "Install".
