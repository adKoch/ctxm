{
  description = "ctxm: a library of combinable project files applied with format-aware merging (Rust core, CLI and server; Svelte web UI)";

  # Every tool used to build, lint, test and run the project comes from here.
  # Versions are pinned by flake.lock; update the tools deliberately with `nix flake update nixpkgs` (a plain
  # `nix flake update` moves the advisory pins too).
  # This file names the inputs and the outputs. What each output holds is a file of nix/, read by name and handed
  # only what it may use (wiki/pages/architecture/toolchain/README.md).
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

    # Advisory data for the dependency audit. Neither is a flake and neither has releases to match to a tool: each
    # is pinned by commit in flake.lock, on its default branch, in the format its reader takes. Only the audit shell
    # reads them, through nix/advisories.nix, so `nix develop` and the product never fetch them
    # (scripts/check-default-shell.sh).
    # Read by cargo-audit (`--db`, `--no-fetch`): RustSec's advisories, one TOML-headed file per advisory.
    advisories-rustsec = {
      url = "github:rustsec/advisory-db";
      flake = false;
    };
    # Read by osv-scanner through npmAdvisories (nix/advisories.nix): GitHub's advisories, one OSV JSON file per
    # advisory.
    advisories-github = {
      url = "github:github/advisory-database";
      flake = false;
    };
  };

  outputs =
    {
      nixpkgs,
      advisories-rustsec,
      advisories-github,
      ...
    }:
    let
      lib = nixpkgs.lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      # Each part takes what the flake hands it once, then what it needs of one system. The advisory inputs go to
      # `advisories` and its result to `namedShells` alone: the product and the default shell are never handed them.
      product = import ./nix/product.nix { inherit lib systems; };
      advisories = import ./nix/advisories.nix { inherit lib advisories-rustsec advisories-github; };
      defaultShell = import ./nix/default-shell.nix { inherit product; };
      namedShells = import ./nix/named-shells.nix { inherit lib; };
    in
    {
      packages = forAllSystems (
        pkgs:
        let
          built = product pkgs;
        in
        {
          default = built.ctxm;
          inherit (built) ctxm;
          release-source = built.source;
        }
      );

      # `nix run .# -- <args>` runs the released ctxm (REQ-005 §2.4; docs/packaging.md).
      apps = forAllSystems (pkgs: {
        default = {
          type = "app";
          program = lib.getExe (product pkgs).ctxm;
          meta.description = "ctxm, the released static binary";
        };
      });

      # The default shell is made once per system and handed to the named shells; it is joined last, so no named
      # shell can take its place.
      devShells = forAllSystems (
        pkgs:
        let
          default = defaultShell pkgs;
        in
        namedShells {
          inherit pkgs default;
          advisories = advisories pkgs;
        }
        // {
          inherit default;
        }
      );
    };
}
