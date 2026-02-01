{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };
      in
      {
        devShells.default = pkgs.mkShell {
          packages = [
            pkgs.nixfmt

            pkgs.cargo
            pkgs.clippy
            pkgs.rustc
            pkgs.rustfmt
            pkgs.rust-analyzer
          ];

          shellHook = ''
            echo 'Entered dev shell..'
            export RUST_LOG=debug
            alias cr='cargo r'
            alias ct='cargo t'
            alias ctn='cargo t -- --nocapture'
            alias cc='cargo c'
            export RUST_BACKTRACE=1
            export PS1="$PS1[nix-shell] "
          '';
        };
      }
    );
}
