# The named dev shells. Large downloads stay out of the default shell, so `nix develop` and scripts/check.sh never
# fetch them (scripts/check-default-shell.sh). Each gets a shell of its own, the default shell plus what one script
# needs, entered with `nix develop .#<name>`. Every shell sets CTXM_DEVSHELL=1, so ensure_devshell
# (scripts/lib/common.sh) stops in any of them; a script needing one of these enters it with
# `ensure_named_shell <name>`, which trusts only CTXM_SHELL, the shell's name, never a value it exports.
# Every attribute here becomes `devShells.<system>.<name>`; flake.nix adds `default` and lets nothing here replace it.
{
  lib,
  advisories,
  defaultShell,
}:
# For one system's package set.
pkgs:
let
  default = defaultShell pkgs;
  advisoryData = advisories pkgs;
in
{
  # The dependency audit (network-security rule 12): the two tools, and the advisory data they read offline.
  audit = default.overrideAttrs (shell: {
    nativeBuildInputs = shell.nativeBuildInputs ++ [
      pkgs.cargo-audit # Cargo.lock against CTXM_RUSTSEC_ADVISORIES
      pkgs.osv-scanner # web/package-lock.json against CTXM_NPM_ADVISORIES
    ];
    CTXM_SHELL = "audit";
    CTXM_RUSTSEC_ADVISORIES = "${advisoryData.rustsec.tree}";
    CTXM_RUSTSEC_ADVISORIES_DAY = advisoryData.rustsec.day;
    CTXM_NPM_ADVISORIES = "${advisoryData.npm.database}";
    CTXM_NPM_ADVISORIES_DAY = advisoryData.npm.day;
  });

  # The real-browser check. Chromium is named by its path and is not on PATH, so nothing finds it by name;
  # the host's PATH stays, so a driver must start CTXM_CHROMIUM itself to never start a host browser.
  browser = default.overrideAttrs {
    CTXM_SHELL = "browser";
    CTXM_CHROMIUM = lib.getExe pkgs.chromium;
  };
}
