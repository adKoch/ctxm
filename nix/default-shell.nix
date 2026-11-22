# The default dev shell: what `nix develop`, .envrc and every script's ensure_devshell enter (scripts/lib/common.sh).
# Handed the product only, never an advisory input: a large download belongs in a shell of nix/named-shells.nix
# (scripts/check-default-shell.sh). A tool added here is fetched on everyone's first entry: the owner's decision.
{ product }:
# For one system's package set.
pkgs:
let
  built = product pkgs;
in
pkgs.mkShell {
  packages = [
    # Rust workspace
    pkgs.cargo
    pkgs.rustc
    pkgs.clippy
    pkgs.rustfmt
    # Third-party notices: the crates' licenses (scripts/notices.sh)
    pkgs.cargo-about
    # Scripts
    pkgs.shellcheck
    pkgs.git # 3-way merges, the library repository, the advisory refresh's ls-remote
    pkgs.coreutils # listed, not left to the stdenv: the time budgets' timeout, tail, env and sleep
    pkgs.jq # the metrics collector, the library's check and the advisory refresh read JSON with it
    # API contract
    pkgs.vacuum-go # validates docs/api/openapi.yaml as OpenAPI 3.x (scripts/check-api.sh)
    # Web UI (web/): Node runs Vite, svelte-check and Vitest; Biome lints and formats it
    built.nodejs
    pkgs.biome
  ];

  # The web UI's node_modules in the store (webNodeModules of nix/product.nix).
  CTXM_WEB_NODE_MODULES = "${built.webNodeModules}/node_modules";
  # The lock file it was built from, so scripts notice a lock changed after the shell was entered
  # (scripts/lib/web.sh).
  CTXM_WEB_LOCK_SHA256 = builtins.hashFile "sha256" ../web/package-lock.json;
  # musl's copyright notice, for scripts/notices.sh.
  CTXM_MUSL_COPYRIGHT = "${built.muslCopyright}";
  # util-linux's setpriv (for the browser check's children; nothing starts it yet) and script (the terminal tests of
  # scripts/lib/tests/, which refuse any other path), by path only: util-linux on PATH would hide the host's programs
  # of the same names, the setuid mount among them.
  CTXM_SETPRIV = pkgs.lib.getExe' pkgs.util-linuxMinimal "setpriv";
  CTXM_SCRIPT = pkgs.lib.getExe' pkgs.util-linuxMinimal "script";

  # scripts/ re-enter the dev shell unless this is set (see scripts/lib/common.sh).
  CTXM_DEVSHELL = "1";
  # Lets rust-analyzer find the standard library sources.
  RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
}
