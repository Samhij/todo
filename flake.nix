{
  description = "A simple CLI todo app";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];

      forAllSystems = nixpkgs.lib.genAttrs systems;

      cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
    in
    {
      packages = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};

          todo = pkgs.rustPlatform.buildRustPackage {
            pname = cargoToml.package.name;
            version = cargoToml.package.version;

            src = pkgs.lib.cleanSource ./.;

            cargoLock.lockFile = ./Cargo.lock;

            meta = {
              description = cargoToml.package.description;
              homepage = cargoToml.package.repository;
              license = pkgs.lib.licenses.mit;
              mainProgram = "todo";
            };
          };
        in
        {
          default = todo;
          ${cargoToml.package.name} = todo;
        }
      );

      apps = forAllSystems (system: {
        default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/todo";
          meta = self.packages.${system}.default.meta;
        };
      });

      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              cargo
              rustc
              rustfmt
              clippy
              rust-analyzer
              gcc
            ];

            RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

            shellHook = ''
              echo "Dev shell tools:"
              printf "  %-14s %s\n" "cargo" "$(cargo --version)"
              printf "  %-14s %s\n" "rustc" "$(rustc --version)"
              printf "  %-14s %s\n" "rustfmt" "$(rustfmt --version)"
              printf "  %-14s %s\n" "clippy" "$(cargo clippy --version)"
              printf "  %-14s %s\n" "rust-analyzer" "$(rust-analyzer --version)"
              printf "  %-14s %s\n" "gcc" "$(gcc --version | head -n1)"
            '';
          };
        }
      );
    };
}
