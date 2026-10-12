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
      devShells = forAllSystems (pkgs: {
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
          ];

          # scripts/ re-enter the dev shell unless this is set (see scripts/lib/common.sh).
          CTXM_DEVSHELL = "1";
          # Lets rust-analyzer find the standard library sources.
          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        };
      });
    };
}
