---
covers: [flake.nix, nix/named-shells.nix, nix/default-shell.nix, scripts/lib/common.sh, scripts/check-default-shell.sh]
reviewed: 2026-11-27
---
# Adding a tool, a shell or an input

Where a new tool, a named shell or a flake input goes; what each shell holds and when it downloads: `shells.md`.

- A tool for every script: `packages` in `nix/default-shell.nix`, and the tool table of `README.md`.
- A tool or download for one script: a shell, one attribute of `nix/named-shells.nix` with `CTXM_SHELL` set to its
  name; `flake.nix` stays as it is. `browser` is the smallest example.
- `ensure_devshell` (`scripts/lib/common.sh`) returns at `CTXM_DEVSHELL=1`, which every shell sets. A script needing
  another shell starts with `ensure_named_shell <name> "$@"` instead (nix rule 6): it enters the shell unless
  `CTXM_SHELL` names it and `CTXM_FLAKE_HASH` is current, never trusting another value the shell exports, and
  before the script's budget; inside another budget it refuses (`../../development/script-budgets/extending.md`). A
  tool that must not hide the host's programs goes in by path, off `PATH`, as `CTXM_CHROMIUM`, `CTXM_SETPRIV` and
  `CTXM_SCRIPT` do (owner, 2026-11-22: "Minimal, by path only"; `util-linuxMinimal`, so the host's setuid `mount` is
  not hidden).
- An input: `inputs` and the `outputs` arguments of `flake.nix`, handed to the one file that reads it. A data input is
  `flake = false`, with a comment naming its reader, handed to `nix/advisories.nix` and read only inside its shell;
  the check finds it in `flake.lock` by its `advisories-` name. A package of a shell joins the check's lists of names
  (`AUDIT_PACKAGES`, `BROWSER_PACKAGES`).
- A named shell also sets `CTXM_FLAKE_HASH`, the hash of `flake.nix`, `flake.lock` and `nix/*.nix`; `print_flake_hash`
  (`scripts/lib/common.sh`) makes it on the host. `ensure_named_shell` enters a shell again when it was built from other
  files than the ones now, and refuses one still stale after entering. Nix reads tracked files only: `git add` a new
  `nix/` file.
- Another part: a `nix/` file of the same form (`README.md`), imported by name.
- A new shell changes neither the default shell's packages and variables nor the product (`nix/product.nix`): the
  check prints the same derivations before and after. What never changes: `default-shell-check.md`, "Beside the
  check".
