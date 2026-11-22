---
covers: [scripts/check-default-shell.sh, scripts/lib/default-shell-*.sh, scripts/check.sh, flake.nix, flake.lock, nix/**]
reviewed: 2026-11-22
---
# The default-shell check

How `scripts/check-default-shell.sh` (halves in `scripts/lib/default-shell-*.sh`), a step of `scripts/check.sh`, keeps
the rule of `shells.md`, what it does not see, and what the flake's files are handed beside it.

- From a plain shell it first enters the default shell.
- It reads the advisory inputs' names and locked hashes from `flake.lock` and the evaluated outputs `devShells` and
  `packages`, never the text of `flake.nix` or `nix/`: moving code between those files changes nothing it sees.
- It checks the default shell, the released `ctxm` and its source archive, on every system, from derivations alone:
  it fetches and builds nothing.
- Each `advisories-*` input is replaced by a stand-in folder while it evaluates, with three sets: `first`, `second`
  (other content and date) and `dated` (the content of `first`, the date of `second`). A checked output fails when
  its closure shows a package of the audit or browser shell (by store name), a stand-in, or an input at the path the
  lock records (a fetch by the flake's own code, `builtins.fetchTree`; the path is computed from the hash); when its
  derivation differs between the sets (path, hash or date, as `pinnedDay` does); or when evaluating it reads an
  advisory file.
- Not seen: a use that changes no derivation (an input only forced, a `pathExists` with the same answer on
  all sets), which would still fetch the input.
- Controls keep it from going blind: the audit shell must show its packages and every stand-in, and differ between
  `first` and `second` and between `first` and `dated` (else a host Nix not dating path inputs hides a read
  of an input's day); the browser shell must show its package; each stand-in must sit where
  the check computes it. A `grep` that errors (not one that finds nothing) fails the check.
- It fails when a named shell's `CTXM_SHELL` is missing or not its attribute name (`ensure_named_shell` enters a
  shell once and refuses one that does not name itself), and when `CTXM_SCRIPT`, `CTXM_SETPRIV` (`util-linuxMinimal`,
  by path) or `CTXM_CHROMIUM`, read from the default and browser shells, is not a store path of its program. Values
  from the flake are printed escaped.
- On success it prints each checked derivation: equal output before and after a change means none changed.

## Beside the check
A file of `nix/` (`README.md`) reaches an input only through what `flake.nix` hands it (or a fetch of its own),
so a use the check would catch shows in the hand-over first.

| File | Is handed |
|---|---|
| `nix/product.nix` | `lib`, the systems |
| `nix/advisories.nix` | `lib`, the advisory inputs |
| `nix/default-shell.nix` | the product |
| `nix/named-shells.nix` | `lib`; per system the default shell and the advisories |

Must not change:
- The product and the default shell are handed no input but nixpkgs; the advisory inputs go to
  `nix/advisories.nix` and its result to `nix/named-shells.nix` only.
- Each part is imported by name, so a `nix/` file not added to git is refused by every command that evaluates it,
  never left out without a sign, as a folder read (`readDir`) would. `nix/advisories.nix` is evaluated only by the
  audit shell and `scripts/check.sh`; the others by `nix develop` and every script too, `nix/product.nix` also by
  `nix build`.
- `default` is made once per system, handed to `nix/named-shells.nix` and joined last in `devShells`, so no
  attribute of that file takes its place. A change to it goes in `nix/default-shell.nix`.
- `../nix` stays in the source archive's file set (`nix/product.nix`), or the archive's flake does not evaluate.
