{
  pkgs,
  windows,
  src,
}:
let
  kitaFor =
    platformPkgs:
    platformPkgs.callPackage ./kita/default.nix {
      inherit windows src;
    };
in
rec {
  # Static (musl), so the binary attached to each GitHub release runs outside
  # Nix.
  kita = kitaFor pkgs.pkgsStatic;
  kita-windows = kitaFor windows.mingw;
  default = kita;
}
