# The named dev shells. Large downloads stay out of the default shell, so `nix develop` and scripts/check.sh never
# fetch them (scripts/check-default-shell.sh). Each gets a shell of its own, the default shell plus what one script
# needs, entered with `nix develop .#<name>`. Every shell sets CTXM_DEVSHELL=1, so ensure_devshell
# (scripts/lib/common.sh) stops in any of them; a script needing one of these enters it with
# `ensure_named_shell <name>`, which trusts only CTXM_SHELL, the shell's name, never a value it exports.
# Every attribute here becomes `devShells.<system>.<name>`; flake.nix adds `default` and lets nothing here replace it.
{ lib }:
# For one system: its package set, its default shell (nix/default-shell.nix) and its advisory data
# (nix/advisories.nix), each made once by flake.nix.
{
  pkgs,
  default,
  advisories,
}:
{
  # The dependency audit (network-security rule 12): the two tools, and the advisory data they read offline.
  audit = default.overrideAttrs (shell: {
    nativeBuildInputs = shell.nativeBuildInputs ++ [
      pkgs.cargo-audit # Cargo.lock against CTXM_RUSTSEC_ADVISORIES
      pkgs.osv-scanner # web/package-lock.json against CTXM_NPM_ADVISORIES
    ];
    CTXM_SHELL = "audit";
    CTXM_RUSTSEC_ADVISORIES = "${advisories.rustsec.tree}";
    CTXM_RUSTSEC_ADVISORIES_DAY = advisories.rustsec.day;
    CTXM_NPM_ADVISORIES = "${advisories.npm.database}";
    CTXM_NPM_ADVISORIES_DAY = advisories.npm.day;
  });

  # The real-browser check. Chromium is named by its path and is not on PATH, so nothing finds it by name;
  # the host's PATH stays, so a driver must start CTXM_CHROMIUM itself to never start a host browser. setpriv is
  # named by its path the same way, for a driver to start instead of a host one; it is also on PATH (util-linux in
  # the default shell), and no driver starts it yet.
  browser = default.overrideAttrs {
    CTXM_SHELL = "browser";
    CTXM_CHROMIUM = lib.getExe pkgs.chromium;
    CTXM_SETPRIV = lib.getExe' pkgs.util-linux "setpriv";
  };
}
