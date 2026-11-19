# Packaging: the release binary

`ctxm` is released as one file per platform (ADR-009), built by the flake. Linux only for now: x86_64,
built and checked (below); aarch64 is declared in the flake but untested: no aarch64 binary has been built or
checked.

## Build
| Command | Gives |
|---|---|
| `nix build` (or `nix build .#ctxm`) | `result/bin/ctxm`, and `result/share/doc/ctxm/` with `LICENSE` and `THIRD-PARTY-NOTICES` |
| `nix build .#release-source` | `result`: `ctxm-<version>-source.tar.gz`, the source that goes with the binary (below) |

The build uses only the flake's inputs and the lock files: Nix fetches each Rust crate named in `Cargo.lock` and each
npm package named in `web/package-lock.json` by its hash, then builds offline in its sandbox. It builds the web UI
(`vite build`, as `scripts/build.sh` does) and embeds it in the binary, so `ctxm serve` serves the UI from the
binary itself. The flake sees tracked files only: `git add` a new file before `nix build`.

## Install: `ctxm` on the PATH
Three ways, each giving the same static binary as `nix build`; all checked on 2026-11-09 (Nix 2.34).

| Way | Command, from the checkout | Puts `ctxm` | Its notices |
|---|---|---|---|
| Script | `scripts/install.sh [folder]` (default `~/.local/bin`) | in that folder, replacing an older `ctxm` there | `LICENSE` and `THIRD-PARTY-NOTICES` in the checkout's root |
| Nix profile | `nix profile add .#ctxm` (or `nix profile install .#ctxm`: older Nix knows only that name, newer keeps it as an alias) | in `~/.nix-profile/bin` | `~/.nix-profile/share/doc/ctxm/` |
| No install | `nix run .# -- <arguments>`, e.g. `nix run .# -- --version` | nowhere: runs it once | as for `nix build` |

- **The script** runs `nix build .#ctxm` (it needs only Nix, not the dev shell), copies the binary into the folder
  under a temporary name, checks that it runs, then renames it to `ctxm` in one step. It says which `ctxm` it
  replaced, where it put the new one and whether that folder is on the `PATH`. When another `ctxm` comes earlier
  on the `PATH` (say `~/.nix-profile/bin/ctxm` from the profile route), it names that one and its version: it is
  the one that runs by name until you remove it or put the folder before it. A link to the installed `ctxm` in an
  earlier folder is not another `ctxm`: it runs the new one. It creates the folder only after a
  successful build, writes nothing outside it and never edits a shell profile: add the folder to `PATH` yourself
  when it says the folder is not there. When the build fails it exits non-zero, leaves an installed `ctxm` as it
  was and creates no folder. `--help` or `-h` prints its usage and changes nothing; any other argument starting
  with `-` is refused as an unknown option (exit 1, nothing built or created), so give a folder named `-x` as
  `./-x`.
- **The profile:** naming `.#ctxm` gives the entry the name `ctxm` (`.#` alone names it after the checkout's
  folder); after pulling a new version `nix profile upgrade ctxm`; `nix profile remove ctxm` removes it.
- From another folder, give the checkout's path instead of `.`: `nix run ~/projects/context-manager# -- --version`.

## What the binary needs
Nothing but a Linux kernel: it is linked statically against musl libc (`static-pie`, no dynamic section entries
for libraries, no interpreter, no `/nix/store` path). libgit2 and zlib are compiled in; no `git`, libgit2, Node or
other tool is needed at run time.

- **Why static, and the trade-off:** a glibc build would need the system's glibc at a version at least as new as
  the build's, and a patched interpreter path; musl makes one file that runs on any Linux. The costs: musl's memory
  allocator is slower than glibc's (ctxm works on small text files, so this does not show), and DNS or locale
  settings of the system are not read (ctxm uses neither; the server listens on `127.0.0.1` only).
- **Size (0.7.0, x86_64):** 8,455,256 bytes (8.1 MiB), symbols stripped.

### How this was checked (for the RC record)
On 2026-10-13, with the x86_64 binary of `nix build`:
1. `ldd result/bin/ctxm` says `statically linked`; `file` says `static-pie linked`; `readelf -d` lists no `NEEDED`
   entry; `strings` finds no `/nix/store` path.
2. In a `docker.io/library/busybox:1.37` container with `--network none` (no git, Node, Nix or libgit2; only
   busybox and a glibc it does not use), a temporary `HOME` and `CTXM_LIBRARY`: `ctxm library init`; a template
   committed to that library from outside; `ctxm apply base` (answered `y`); a new library commit and a local edit;
   `ctxm update` (a conflict, exit 2, as expected) and `ctxm status`; `ctxm serve --port 7499`, then `wget` of `/`
   returned the page with its nonce and the page's script asset (335,687 bytes).

## Third-party notices
`THIRD-PARTY-NOTICES` (repository root, and in `result/share/doc/ctxm/`) holds the license text and copyright notice
of everything the binary contains: libgit2 with its bundled components (its `COPYING` and `AUTHORS`), zlib, musl,
the Rust standard library, every Rust crate the CLI links (from `cargo-about`) and every non-development npm
package of the web UI. `scripts/notices.sh` writes it; `scripts/check-notices.sh` (part of `scripts/check.sh`)
fails when the file differs from what the locks give, so a dependency added without its notice fails the check.
A crate under a license not listed in `scripts/notices/about.toml` (permissive licenses only) fails it too.

## The LGPL obligation (libgit2's xdiff)
libgit2 compiles in xdiff, licensed under the LGPL 2.1 or later; ctxm links it statically. The obligation is met by
shipping the complete corresponding source with every binary, in one of two ways: in the same bundle as the binary
(LGPL 2.1 section 6(a): the source accompanies the work) or on the same download page as the binary (section 6(d):
equivalent access to copy the source from the same place). In these words (also in `THIRD-PARTY-NOTICES`, part 1):

> Every released ctxm binary comes with its complete corresponding source, the archive
> `ctxm-<version>-source.tar.gz`: in the same bundle as the binary (LGPL 2.1 section 6(a)), or published on the
> same download page as the binary (section 6(d)). The archive holds ctxm's own source, the source of libgit2
> with xdiff, every other Rust crate and the built web UI, so you can change xdiff (or any other part) and rebuild
> and relink ctxm, without a network, with Rust and a C compiler: unpack it, change the files in
> `vendor/libgit2-sys-<version>/libgit2/deps/xdiff/`, and run `cargo build --release --offline --package ctxm-cli`.

So whoever publishes a binary puts the archive of the same commit (`nix build .#release-source`) in the same bundle
or on the same download page, and `LICENSE` and `THIRD-PARTY-NOTICES` with both. Checked on 2026-10-13: the archive (17.6 MB) unpacked, one xdiff
file changed, the build above with an empty `CARGO_HOME` compiled libgit2 from the changed source and linked `ctxm`.
The rebuilt binary links the system's glibc dynamically; that is enough to relink, not the release build.

## Not covered
An aarch64 binary (declared, untested), macOS and Windows builds, signing, and distribution channels.
