{
  description = "JokeDB web application and development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { nixpkgs, flake-utils, ... }:
    flake-utils.lib.eachSystem [ "x86_64-linux" "aarch64-linux" ] (system:
      let
        pkgs = import nixpkgs { inherit system; };
        inherit (pkgs.lib) fileset;
        jokedb = pkgs.rustPlatform.buildRustPackage {
          pname = "jokedb";
          version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
          src = fileset.toSource {
            root = ./.;
            fileset = fileset.unions [
              ./Cargo.toml ./Cargo.lock ./build.rs ./src ./static ./templates ./migrations ./tests
            ];
          };
          cargoLock.lockFile = ./Cargo.lock;
          nativeCheckInputs = [ pkgs.rustfmt pkgs.clippy ];
          preCheck = ''
            cargo fmt --all -- --check
            cargo clippy --offline --locked --all-targets --all-features -- -D warnings
          '';
          meta.mainProgram = "jokedb";
        };
      in {
        packages.default = jokedb;
        apps.default = {
          type = "app";
          program = "${jokedb}/bin/jokedb";
          meta.description = "Run the JokeDB HTTP server";
        };
        checks.default = jokedb;
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo rustc clippy rustfmt sqlite
            python3 uv ansible ansible-lint yamlfmt openssl mariadb opentofu awscli2 infracost jq openssh rsync
          ];
        };
      });
}
