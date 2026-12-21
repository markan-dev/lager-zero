{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {
    nixpkgs,
    flake-utils,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        pkgs = nixpkgs.legacyPackages.${system};
      in {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            espflash
            espup
            rustup
          ];

          shellHook = ''
            if [ ! -f "export-esp.sh" ]; then
              espup install -t "esp32s3" -f "export-esp.sh" -v "1.98.0"
            fi
            source "export-esp.sh"
          '';
        };
      }
    );
}
