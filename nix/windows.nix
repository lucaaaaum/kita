# What building for Windows needs, shared by the shells and the packages.
{ pkgs }:
rec {
  # MinGW-w64: the linker Rust uses for the Windows target, plus the C compiler
  # for crates that build C code (like Lua inside mlua).
  mingw = pkgs.pkgsCross.mingw-msvcrt-x86_64;
  gcc = mingw.buildPackages.gcc;
  # Tells cargo how to compile C code and link for Windows. The compiler and
  # archiver are named for the target, since a Nix build exports CC and AR for
  # the platform it builds kita for, which may not be Windows.
  env = {
    CC_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-gcc";
    AR_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-ar";
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "x86_64-w64-mingw32-gcc";
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib";
  };
}
