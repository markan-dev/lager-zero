{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {
    nixpkgs,
    fenix,
    flake-utils,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [fenix.overlays.default];
        };

        toolchain = fenix.packages.${system}.fromToolchainFile {
          file = ./rust-toolchain.toml;
          sha256 = "sha256-g4IRGaswD2lnu3POfqmHlVmEA9/e5KwTKvcfWJi4b30=";
        };
      in {
        devShells.default = pkgs.mkShell {
          buildInputs = [
            toolchain
            pkgs.espflash
            pkgs.cargo-nextest
          ];
        };
      }
    );
}
