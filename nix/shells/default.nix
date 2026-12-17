{
  pkgs,
  windows,
}:
let
  # Stable Rust with the standard library for 64-bit Windows, so cargo can build
  # .exe files from Linux.
  rust = pkgs.rust-bin.stable.latest.default.override {
    extensions = [
      "rust-src"
      "rust-analyzer"
    ];
    targets = [ "x86_64-pc-windows-gnu" ];
  };
in
{
  default = pkgs.mkShell (
    windows.env
    // {
      packages = [
        rust
        windows.gcc
        pkgs.wineWow64Packages.stable # runs the built .exe files on Linux
      ];
      # The default target (Windows) is set in .cargo/config.toml. This makes
      # `cargo run` start the .exe under Wine.
      CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER = "wine";
      # Keeps Wine's state inside the repo instead of ~/.wine.
      shellHook = ''
        export WINEPREFIX="$PWD/.wine"
        export WINEDEBUG=-all
      '';
    }
  );
  # Only what the CI's lint needs, so it doesn't fetch Wine or rust-analyzer.
  ci = pkgs.mkShell (
    windows.env
    // {
      packages = [
        (pkgs.rust-bin.stable.latest.minimal.override {
          extensions = [ "clippy" ];
          targets = [ "x86_64-pc-windows-gnu" ];
        })
        windows.gcc
      ];
    }
  );
}
