# Setup

1. Install Nix with flakes enabled.
2. Run any script (`scripts/check.sh`); it enters the pinned dev shell by itself. Or run `nix develop`, or
   `direnv allow` once to load the shell on `cd`. direnv reloads it when `flake.nix`, `flake.lock`, a file in or
   below `nix/`, `web/package.json` or `web/package-lock.json` changes (`.envrc` watches them); a script run inside
   the loaded shell does not enter it again. `.envrc` needs direnv 2.26.0 or later (`watch_dir`). With nix-direnv,
   use 2.5.0 or later: an older one keeps its cached shell when only a watched file changed.

## The audit and browser shells
`nix develop` enters the default shell, which is all `scripts/check.sh` needs. Two large downloads stay out of it,
each in a shell of its own (`nix/named-shells.nix`):

| Shell | Enter | Brings | The first entry downloads |
|---|---|---|---|
| `audit` | `nix develop .#audit` | `cargo-audit`, `osv-scanner` and the advisory data they read offline | the advisory data: 800 MB, 3.3 GB in the store |
| `browser` | `nix develop .#browser` | Chromium, at `$CTXM_CHROMIUM` and not on the `PATH` | Chromium: 1.9 GB |

A script that needs one enters it by itself, before its time budget starts (`scripts.md`, "Time budgets"); entering
needs the network again after a garbage collection removed the download. `direnv` loads only the default shell.

## setpriv and script
Every shell has util-linux's `setpriv` and `script` (from `util-linuxMinimal`) by path only: `$CTXM_SETPRIV` and
`$CTXM_SCRIPT`. They are started by those paths only. `script` is started by the terminal tests of `scripts/test.sh`
and by the colour probe (`scripts/probe-terminal-colour.sh`, `scripts.md`), both of
which refuse any other path. `setpriv` is started by the browser check's guard tests in `scripts/test.sh`
(`scripts/browser/tests/children.test.mjs`) and by the browser check (`scripts/browser-check.sh`), which starts the
browser and `ctxm serve` by it, so they end with the check, and refuses any other path. Nothing of util-linux is on
the shell's `PATH`, so no host program is hidden: `mount`, `umount`, `chsh` and the other setuid wrappers stay the
host's, and `setpriv` or `script` typed by name is the host's, if it has one.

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
