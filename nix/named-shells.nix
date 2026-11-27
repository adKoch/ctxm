# The named dev shells. Large downloads stay out of the default shell, so `nix develop` and scripts/check.sh never
# fetch them (scripts/check-default-shell.sh). Each gets a shell of its own, the default shell plus what one script
# needs, entered with `nix develop .#<name>`. Every shell sets CTXM_DEVSHELL=1, so ensure_devshell
# (scripts/lib/common.sh) stops in any of them; a script needing one of these enters it with
# `ensure_named_shell <name>`, which trusts only CTXM_SHELL, the shell's name, and CTXM_FLAKE_HASH, the hash of the
# flake's files, never a value it exports: a shell entered before the flake changed is entered again.
# Every attribute here becomes `devShells.<system>.<name>`; flake.nix adds `default` and lets nothing here replace it.
{ lib }:
# For one system: its package set, its default shell (nix/default-shell.nix) and its advisory data
# (nix/advisories.nix), each made once by flake.nix.
{
  pkgs,
  default,
  advisories,
}:
let
  # The flake's files, in the order print_flake_hash (scripts/lib/common.sh) reads them: the sha256 of each, joined,
  # then hashed again. Both sides must agree byte for byte.
  nixFiles = lib.sort (a: b: a < b) (
    builtins.filter (name: lib.hasSuffix ".nix" name) (builtins.attrNames (builtins.readDir ./.))
  );
  flakeFiles = [
    ../flake.nix
    ../flake.lock
  ] ++ map (name: ./. + "/${name}") nixFiles;
  flakeHash = builtins.hashString "sha256" (
    lib.concatMapStrings (file: builtins.hashFile "sha256" file) flakeFiles
  );
  withFlakeHash = lib.mapAttrs (_: shell: shell.overrideAttrs { CTXM_FLAKE_HASH = flakeHash; });
in
withFlakeHash {
  # The dependency audit (network-security rule 12): the two tools, and the advisory data they read offline. The
  # audit and the refresh start each tool by the path its variable gives, never by name
  # (scripts/lib/advisories-scan.sh), and the audit refuses a shell whose four values are not the ones this flake
  # gives (scripts/lib/advisories.sh).
  audit = default.overrideAttrs (shell: {
    nativeBuildInputs = shell.nativeBuildInputs ++ [
      pkgs.cargo-audit
      pkgs.osv-scanner
    ];
    CTXM_SHELL = "audit";
    CTXM_CARGO_AUDIT = lib.getExe pkgs.cargo-audit; # Cargo.lock against CTXM_RUSTSEC_ADVISORIES
    CTXM_OSV_SCANNER = lib.getExe pkgs.osv-scanner; # web/package-lock.json against CTXM_NPM_ADVISORIES
    CTXM_RUSTSEC_ADVISORIES = "${advisories.rustsec}";
    CTXM_NPM_ADVISORIES = "${advisories.npm}";
  });

  # The real-browser check. Chromium is named by its path and is not on PATH, so nothing finds it by name;
  # the host's PATH stays, so a driver must start CTXM_CHROMIUM itself to never start a host browser. setpriv, for
  # the browser check's children, comes by path the same way from the default shell (CTXM_SETPRIV); it starts each one.
  browser = default.overrideAttrs {
    CTXM_SHELL = "browser";
    CTXM_CHROMIUM = lib.getExe pkgs.chromium;
  };
}
