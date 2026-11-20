---
covers: [scripts/check-default-shell.sh, scripts/check.sh, flake.nix, flake.lock]
reviewed: 2026-11-20
---
# The default-shell check

How `scripts/check-default-shell.sh`, a step of `scripts/check.sh`, keeps the rule of `shells.md`, and what it does
not see.

- It checks the default shell, the released `ctxm` and its source archive, on every system of the flake, from the
  derivations alone: it fetches and builds nothing; the store gets only the stand-ins and the derivations.
- Each `advisories-*` input of `flake.lock` is replaced by a stand-in folder while it evaluates, twice, with two sets
  that differ in content and date. A checked output fails when its closure shows a package of the audit or browser
  shell (by store name) or a stand-in, when its derivation differs between the sets (it uses an input's path, hash
  or date, as `pinnedDay` does), or when evaluating it reads an advisory file.
- Not seen: a use that changes no derivation, such as an input only forced or a `pathExists` with the same answer on
  both sets. In the real flake that use would still fetch the input.
- Controls keep it from going blind: the audit shell must show its packages and every stand-in, and differ between
  the sets; the browser shell must show its package; each stand-in must be where the check computes it.
- It fails when a named shell's `CTXM_SHELL` is not its attribute name, since `ensure_named_shell` enters a shell
  until `CTXM_SHELL` names it.
- On success it prints each checked derivation: equal output before and after a flake change means none changed.
