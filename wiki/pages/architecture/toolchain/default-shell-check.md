---
covers: [scripts/check-default-shell.sh, scripts/check.sh, flake.nix, flake.lock, nix/**]
reviewed: 2026-11-22
---
# The default-shell check

How `scripts/check-default-shell.sh`, a step of `scripts/check.sh`, keeps the rule of `shells.md`, what it does not
see, and what the flake's files are handed beside it.

- It reads the input names of `flake.lock` and the evaluated outputs `devShells` and `packages`, never the text of
  `flake.nix` or `nix/`: moving code between those files changes nothing it sees.
- It checks the default shell, the released `ctxm` and its source archive, on every system of the flake, from the
  derivations alone: it fetches and builds nothing; the store gets only the stand-ins and the derivations.
- Each `advisories-*` input of `flake.lock` is replaced by a stand-in folder while it evaluates, twice, with two sets
  that differ in content and date. A checked output fails when its closure shows a package of the audit or browser
  shell (by store name) or a stand-in, when its derivation differs between the sets (it uses an input's path, hash
  or date, as `pinnedDay` does), or when evaluating it reads an advisory file.
- Not seen: a use that changes no derivation, such as an input only forced or a `pathExists` with the same answer on
  both sets. In the real flake that use would still fetch the input. Nor an input a file fetches by itself from the
  lock (`builtins.fetchTree`): no stand-in replaces it, so the check passes.
- Controls keep it from going blind: the audit shell must show its packages and every stand-in, and differ between
  the sets; the browser shell must show its package; each stand-in must be where the check computes it.
- It fails when a named shell's `CTXM_SHELL` is not its attribute name, since `ensure_named_shell` enters a shell
  until `CTXM_SHELL` names it.
- Not yet read: `CTXM_SETPRIV` and `CTXM_SCRIPT` (`setpriv` and `script` of `util-linuxMinimal`, by path, so nothing of
  util-linux is on `PATH`) and `CTXM_CHROMIUM`; the check does not test that they are store paths.
- On success it prints each checked derivation: equal output before and after a flake change means none changed.

## Beside the check
A file of `nix/` (`README.md`) reaches an input only through what `flake.nix` hands it, short of fetching it itself,
so a use the check would catch shows in the hand-over first. The check does not rely on this.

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
