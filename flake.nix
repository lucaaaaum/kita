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
        # Stable Rust with the standard library for 64-bit Windows, so cargo can
        # build .exe files from Linux.
        rust = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
          ];
          targets = [ "x86_64-pc-windows-gnu" ];
        };
        # MinGW-w64: the linker Rust uses for the Windows target, plus the C
        # compiler for crates that build C code (like Lua inside mlua).
        mingw = pkgs.pkgsCross.mingw-msvcrt-x86_64;
      in
      {
        devShells.default = pkgs.mkShell {
          packages = [
            rust
            mingw.buildPackages.gcc
            pkgs.wineWow64Packages.stable # runs the built .exe files on Linux
          ];
          # The Windows target is the default, and `cargo run` starts the .exe
          # under Wine.
          CARGO_BUILD_TARGET = "x86_64-pc-windows-gnu";
          CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "x86_64-w64-mingw32-gcc";
          CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib";
          CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER = "wine";
          # Keeps Wine's state inside the repo instead of ~/.wine.
          shellHook = ''
            export WINEPREFIX="$PWD/.wine"
            export WINEDEBUG=-all
          '';
        };
      }
    );
}
