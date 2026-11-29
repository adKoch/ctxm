---
covers: [nix/**, flake.nix]
reviewed: 2026-11-29
---
# What the flake hands its files

What `flake.nix` hands each file of `nix/`, and what must not change in the hand-over, so a use of an advisory input
shows there before the default-shell check has to catch it (`default-shell-check.md`).

A file of `nix/` (`README.md`) reaches an input only through what `flake.nix` hands it (or a fetch of its own),
so a use the check would catch shows in the hand-over first.

| File | Is handed |
|---|---|
| `nix/product.nix` | `lib`, the systems |
| `nix/advisories.nix` | the advisory inputs |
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
