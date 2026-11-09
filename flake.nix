{
  description = "ctxm: a library of combinable project files applied with format-aware merging (Rust core, CLI and server; Svelte web UI)";

  # Every tool used to build, lint, test and run the project comes from here.
  # Versions are pinned by flake.lock; update deliberately with `nix flake update`.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs =
    { nixpkgs, ... }:
    let
      lib = nixpkgs.lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      version = (lib.importTOML ./Cargo.toml).workspace.package.version;

      # What builds ctxm: the Rust workspace and the web UI with their locks, the scripts, docs and notices.
      sourceTree = lib.fileset.toSource {
        root = ./.;
        fileset = lib.fileset.unions [
          ./Cargo.toml
          ./Cargo.lock
          ./crates
          ./tests
          ./web
          ./scripts
          ./docs
          ./flake.nix
          ./flake.lock
          ./rustfmt.toml
          ./clippy.toml
          ./LICENSE
          ./THIRD-PARTY-NOTICES
        ];
      };

      # What the dev shell and the release build share, for one system's package set.
      parts =
        pkgs:
        let
          nodejs = pkgs.nodejs;
        in
        rec {
          inherit nodejs;
          # The web UI's npm packages, fetched by Nix from the URLs and integrity hashes in web/package-lock.json
          # (nothing else is fetched; npm itself runs offline). Only package.json and the lock are read, so editing
          # web/src does not rebuild it. scripts/lib/web.sh links web/node_modules to it.
          webNodeModules = pkgs.importNpmLock.buildNodeModules {
            inherit nodejs;
            package = lib.importJSON ./web/package.json;
            packageLock = lib.importJSON ./web/package-lock.json;
          };

          # The web UI's static files (what scripts/build.sh puts in web/dist/), built in the sandbox from
          # webNodeModules: no network.
          webDist = pkgs.stdenv.mkDerivation {
            pname = "ctxm-web-dist";
            version = (lib.importJSON ./web/package.json).version;
            src = lib.fileset.toSource {
              root = ./web;
              fileset = lib.fileset.difference ./web ./web/tests;
            };
            nativeBuildInputs = [ nodejs ];
            # node_modules must be a real folder of links: Vite writes its bundled config into it.
            buildPhase = ''
              runHook preBuild
              mkdir node_modules
              for entry in ${webNodeModules}/node_modules/* ${webNodeModules}/node_modules/.[!.]*; do
                ln -s "$entry" "node_modules/''${entry##*/}"
              done
              node_modules/.bin/vite build --logLevel warn
              node scripts/check-dist.mjs dist
              runHook postBuild
            '';
            installPhase = ''
              runHook preInstall
              cp -r dist "$out"
              runHook postInstall
            '';
          };

          # The release binary links musl statically: its COPYRIGHT, from the musl it links, goes into
          # THIRD-PARTY-NOTICES (scripts/notices.sh).
          muslCopyright = pkgs.runCommand "musl-copyright" { } ''
            tar -xzf ${pkgs.pkgsStatic.musl.src} --wildcards '*/COPYRIGHT' -O > "$out"
          '';

          # The released `ctxm`: one statically linked (musl) binary with the web UI embedded by
          # crates/server/build.rs (ADR-009). Only the CLI package is built; the tests run in scripts/test.sh.
          ctxm = pkgs.pkgsStatic.rustPlatform.buildRustPackage {
            pname = "ctxm";
            inherit version;
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                ./Cargo.toml
                ./Cargo.lock
                ./crates
                ./tests/e2e
                ./LICENSE
                ./THIRD-PARTY-NOTICES
              ];
            };
            cargoLock.lockFile = ./Cargo.lock;
            cargoBuildFlags = [
              "--package"
              "ctxm-cli"
            ];
            doCheck = false;
            # Symbols too, not only debug sections: a smaller download; panics still name the file and line.
            stripAllList = [ "bin" ];
            postPatch = ''
              mkdir -p web
              cp -r ${webDist} web/dist
            '';
            # The notices travel with the binary (ADR-013).
            postInstall = ''
              install -Dm644 LICENSE THIRD-PARTY-NOTICES -t "$out/share/doc/ctxm"
            '';
            meta = {
              description = "A library of combinable project files applied with format-aware merging";
              license = lib.licenses.asl20;
              mainProgram = "ctxm";
              platforms = systems;
            };
          };

          # The source that goes with every released binary (LGPL-2.1 section 6 for libgit2's xdiff;
          # docs/packaging.md): ctxm's source, the built web UI and every Rust crate vendored, libgit2 included,
          # so `cargo build --offline` rebuilds and relinks ctxm without a network.
          source = pkgs.runCommand "ctxm-${version}-source.tar.gz" { } ''
            root=ctxm-${version}
            cp -r --no-preserve=mode ${sourceTree} "$root"
            cp -r --no-preserve=mode ${webDist} "$root/web/dist"
            cp -rL --no-preserve=mode ${ctxm.cargoDeps} "$root/vendor"
            rm -r "$root/vendor/.cargo" "$root/vendor/Cargo.lock"
            mkdir -p "$root/.cargo"
            printf '%s\n' '[source.crates-io]' 'replace-with = "vendored-sources"' \
              '[source.vendored-sources]' 'directory = "vendor"' > "$root/.cargo/config.toml"
            tar --sort=name --mtime=@1 --owner=0 --group=0 --numeric-owner -czf "$out" "$root"
          '';
        };
    in
    {
      packages = forAllSystems (
        pkgs:
        let
          built = parts pkgs;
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
          program = lib.getExe (parts pkgs).ctxm;
          meta.description = "ctxm, the released static binary";
        };
      });

      devShells = forAllSystems (
        pkgs:
        let
          built = parts pkgs;
        in
        {
          default = pkgs.mkShell {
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
              pkgs.git # 3-way merges and the library repository
              # API contract
              pkgs.vacuum-go # validates docs/api/openapi.yaml as OpenAPI 3.x (scripts/check-api.sh)
              # Web UI (web/): Node runs Vite, svelte-check and Vitest; Biome lints and formats it
              built.nodejs
              pkgs.biome
            ];

            # The web UI's node_modules in the store (webNodeModules above).
            CTXM_WEB_NODE_MODULES = "${built.webNodeModules}/node_modules";
            # The lock file it was built from, so scripts notice a lock changed after the shell was entered
            # (scripts/lib/web.sh).
            CTXM_WEB_LOCK_SHA256 = builtins.hashFile "sha256" ./web/package-lock.json;
            # musl's copyright notice, for scripts/notices.sh.
            CTXM_MUSL_COPYRIGHT = "${built.muslCopyright}";

            # scripts/ re-enter the dev shell unless this is set (see scripts/lib/common.sh).
            CTXM_DEVSHELL = "1";
            # Lets rust-analyzer find the standard library sources.
            RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
          };
        }
      );
    };
}
