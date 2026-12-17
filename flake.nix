{
  description = "kita, the Windows installer framework";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };
        windows = import ./nix/windows.nix { inherit pkgs; };
      in
      {
        packages = import ./nix/packages {
          inherit pkgs windows;
          src = self;
        };
        devShells = import ./nix/shells { inherit pkgs windows; };
      }
    );
}
