# Roadmap

## Foundation

### Language

- [x] Rust for both the compiler and the runtime.

### Development environment

- [x] Nix dev shell with Rust, the Windows target, MinGW-w64 as the linker, and Wine, so kita builds and runs from Linux.
- [ ] Cargo workspace with the compiler and the runtime stub.
- [ ] Release profile tuned for a small stub (size optimisation, LTO, stripped symbols, `panic = "abort"`).
- [ ] Manifest compiled into every `.exe`, enabling modern visual styles (Common Controls v6) and DPI awareness.
- [ ] CI that builds on Linux and runs the tests on a Windows runner.

## Scripting

- [ ] Choose Lua, JavaScript or both for installer scripts.
- [ ] Embed the engine in the compiler and the runtime.
- [ ] Scripting API: installer metadata, files to install, pages, and hooks around each install step.

## Compiler

- [ ] `kita build setup.lua` command that turns a script into a single `setup.exe`.
- [ ] Payload format: the compressed files and the script, appended to the runtime stub.
- [ ] Compression format.
- [ ] Errors that point to the line in the script that caused them.

## Runtime

### Wizard

- [ ] Main window with a banner, a page area and Back/Next/Cancel buttons, built from native Windows controls.
- [ ] Built-in pages: welcome, license, install directory, progress and finish.
- [ ] Custom pages defined by the script.

### Installation

- [ ] Extracting the payload to the install directory.
- [ ] Per-user installs without admin rights, and per-machine installs that ask for elevation.
- [ ] Start menu and desktop shortcuts.
- [ ] Registry entries.
- [ ] Entry in Windows' installed apps list, pointing to the uninstaller.
- [ ] Rolling back a cancelled or failed install.

### Uninstaller

- [ ] Uninstall log written during the install, so the uninstaller removes exactly what was installed.

## Distribution

- [ ] Signing the generated `setup.exe`, also from Linux (`osslsigncode`).

## Later

- [ ] Installing onto a remote Linux server from the Windows machine running the installer.
