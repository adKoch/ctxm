---
covers: [scripts/check-default-shell.sh, scripts/lib/default-shell-*.sh, scripts/check.sh, flake.nix, flake.lock, nix/**]
reviewed: 2026-11-29
---
# The default-shell check

How `scripts/check-default-shell.sh` (halves in `scripts/lib/default-shell-*.sh`), a step of `scripts/check.sh`, keeps
the rule of `shells.md`, what it does not see, and what the flake's files are handed beside it.

- From a plain shell it first enters the default shell.
- It reads the advisory inputs' names and locked hashes from `flake.lock` and the evaluated outputs `devShells` and
  `packages`, never the text of `flake.nix` or `nix/`: moving code between those files changes nothing it sees.
- It checks the default shell, the released `ctxm` and its source archive, on every system, from derivations alone:
  it fetches and builds nothing, short of a fetch by the flake's own code while evaluating.
- Each `advisories-*` input is replaced by a stand-in folder while it evaluates, with two sets: `first` and
  `second` (other content and another date). A checked output fails when its closure shows a package of the audit or
  browser shell (by store name), a stand-in, or an input at its locked path (a `builtins.fetchTree` of the flake's
  own); when its derivation differs between the sets (path, hash or date); or when evaluating it reads an advisory
  file.
- Not seen: a use that changes no derivation (an input only forced, a `pathExists` with the same answer on all
  sets); a fetch of its own at another path, or only read while evaluating.
- Controls keep it from going blind: the audit shell must show its packages and every stand-in, and differ between
  the sets; the host's Nix must date each stand-in from its files (`nix flake metadata`,
  `require_stand_ins_dated`), or a read of an input's date alone would look the same with both sets (nothing in the
  flake reads one now); the browser shell must show its package; each stand-in must sit where the check computes
  it. A `grep` that errors fails the check.
- It fails when a named shell's `CTXM_SHELL` is not its name, when its `CTXM_FLAKE_HASH` is not `print_flake_hash`'s,
  and when
`CTXM_SCRIPT`, `CTXM_SETPRIV` (`util-linuxMinimal`, by path), `CTXM_CHROMIUM`, `CTXM_CARGO_AUDIT` or `CTXM_OSV_SCANNER`
  is not a
  store path of its program, or is a variable it has no pattern for. Values and output names from the flake are
  printed escaped.
- Every named shell must also be judged for its `named` and `flakehash` (a role dropped from `SHELL_ROLES` fails the
  control, `default-shell-named.test.mjs`); a hash that differs is most likely a new `nix/` file not added to git
  (`git add` it).
- On success it prints each checked derivation: equal output across a change means none changed.

What the flake hands its files, and what must not change there: `nix-hand-over.md`.
