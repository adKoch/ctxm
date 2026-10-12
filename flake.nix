{
  description = "ctxm: a library of combinable project files applied with format-aware merging (Rust core, CLI and server; Svelte web UI)";

  # Every tool used to build, lint, test and run the project comes from here.
  # Versions are pinned by flake.lock; update deliberately with `nix flake update`.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs =
    { nixpkgs, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      devShells = forAllSystems (
        pkgs:
        let
          nodejs = pkgs.nodejs;
          # The web UI's npm packages, fetched by Nix from the URLs and integrity hashes in web/package-lock.json
          # (nothing else is fetched; npm itself runs offline). Only package.json and the lock are read, so editing
          # web/src does not rebuild it. scripts/lib/web.sh links web/node_modules to it.
          webNodeModules = pkgs.importNpmLock.buildNodeModules {
            inherit nodejs;
            package = nixpkgs.lib.importJSON ./web/package.json;
            packageLock = nixpkgs.lib.importJSON ./web/package-lock.json;
          };
        in
        {
          default = pkgs.mkShell {
            packages = [
              # Rust workspace
              pkgs.cargo
              pkgs.rustc
              pkgs.clippy
              pkgs.rustfmt
              # Scripts
              pkgs.shellcheck
              pkgs.git # 3-way merges and the library repository
              # API contract
              pkgs.vacuum-go # validates docs/api/openapi.yaml as OpenAPI 3.x (scripts/check-api.sh)
              # Web UI (web/): Node runs Vite, svelte-check and Vitest; Biome lints and formats it
              nodejs
              pkgs.biome
            ];

            # The web UI's node_modules in the store (webNodeModules above).
            CTXM_WEB_NODE_MODULES = "${webNodeModules}/node_modules";
            # The lock file it was built from, so scripts notice a lock changed after the shell was entered
            # (scripts/lib/web.sh).
            CTXM_WEB_LOCK_SHA256 = builtins.hashFile "sha256" ./web/package-lock.json;

            # scripts/ re-enter the dev shell unless this is set (see scripts/lib/common.sh).
            CTXM_DEVSHELL = "1";
            # Lets rust-analyzer find the standard library sources.
            RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
          };
        }
      );
    };
}
