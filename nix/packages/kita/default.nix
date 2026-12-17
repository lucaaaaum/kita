# kita, built to run on the platform of the package set it's called from.
{
  stdenv,
  buildPackages,
  makeRustPlatform,
  windows,
  src,
}:
let
  # Runs on the build machine. Whatever platform kita runs on, its build.rs
  # builds the stub for Windows.
  rust = buildPackages.rust-bin.stable.latest.minimal.override {
    targets = [
      stdenv.hostPlatform.rust.rustcTarget
      "x86_64-pc-windows-gnu"
    ];
  };
  rustPlatform = makeRustPlatform {
    cargo = rust;
    rustc = rust;
  };
in
rustPlatform.buildRustPackage {
  pname = "kita";
  version = "dev";
  inherit src;
  cargoLock.lockFile = "${src}/Cargo.lock";
  cargoBuildFlags = [
    "--package"
    "kita"
  ];
  nativeBuildInputs = [ windows.gcc ];
  # nixpkgs makes zstd-sys link the zstd from Nix, which on Windows is a DLL.
  # Its bundled copy is linked statically, so kita stays a single file.
  preBuild = ''
    unset ZSTD_SYS_USE_PKG_CONFIG
  '';
  env = windows.env;
  doCheck = false;
  meta.mainProgram = "kita";
}
