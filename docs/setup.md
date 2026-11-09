# Setup

1. Install Nix with flakes enabled.
2. Run any script (`scripts/check.sh`); it enters the pinned dev shell by itself. Or run `nix develop`, or
   `direnv allow` once to load the shell on `cd`.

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
