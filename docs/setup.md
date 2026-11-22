# Setup

1. Install Nix with flakes enabled.
2. Run any script (`scripts/check.sh`); it enters the pinned dev shell by itself. Or run `nix develop`, or
   `direnv allow` once to load the shell on `cd`. direnv reloads it when `flake.nix`, `flake.lock` or a file of
   `nix/` changes (`.envrc` watches `nix/*.nix`); a script run inside the loaded shell does not enter it again.

## The audit and browser shells
`nix develop` enters the default shell, which is all `scripts/check.sh` needs. Two large downloads stay out of it,
each in a shell of its own (`nix/named-shells.nix`):

| Shell | Enter | Brings | The first entry downloads |
|---|---|---|---|
| `audit` | `nix develop .#audit` | `cargo-audit`, `osv-scanner` and the advisory data they read offline | the advisory data: 800 MB, 3.3 GB in the store |
| `browser` | `nix develop .#browser` | Chromium, at `$CTXM_CHROMIUM` and not on the `PATH`, and `setpriv` at `$CTXM_SETPRIV` | Chromium: 1.9 GB |

A script that needs one enters it by itself, before its time budget starts (`scripts.md`, "Time budgets"); entering
needs the network again after a garbage collection removed the download. `direnv` loads only the default shell.

## Host programs the shells hide
Every shell has util-linux (for `setpriv` and `script`), and its programs come before the host's on `PATH`:
`mount`, `umount`, `chsh`, `chfn`, `login`, `runuser`, `more`, `getopt`, `flock`, `rename`, `wall`, `write` and the
rest of its `bin/`. `kill` stays coreutils', and `su` the host's (nixpkgs' util-linux has none). A file in the store
has no setuid bit, so a program the host installs setuid fails inside a shell where it needs root; on NixOS these are
`mount`, `umount` and `chsh` (setuid wrappers in `/run/wrappers/bin`). Run them outside the shell, or by that path.

## Web UI packages
The dev shell brings Node and Biome, and builds the web UI's npm packages from `web/package-lock.json` (Nix fetches
each package the lock names, checked against its integrity hash; nothing else is fetched). The first entry into the
shell downloads them, about 100 packages; later entries reuse them until the lock changes. The scripts link
`web/node_modules/` to them; do not run `npm install` there (`web-ui.md`).

## Native build requirements
The git library adapter builds libgit2 from source (`git2` with `vendored-libgit2`, no HTTPS/SSH, so no OpenSSL;
ADR-009). That needs a C compiler, which the dev shell already provides (`mkShell` brings the standard C toolchain),
so nothing extra is installed. Outside the dev shell install a C compiler. The first build compiles libgit2
(about 20 s); the `ctxm` binary needs no `git` or libgit2 at run time, and the adapter's tests pass without `git` on
`PATH`.
zlib is built and linked statically too (`libz-sys` with its `static` feature), whether or not the host has
`pkg-config` or a system zlib.

## Release binary
`nix build` makes the released, statically linked `ctxm`; `packaging.md` says how and what goes with it.
To run `ctxm` from any folder, `scripts/install.sh` builds it and puts it in `~/.local/bin` (or the folder you
give); `nix profile add .#ctxm` and `nix run .#` are the alternatives (`packaging.md`, "Install").
