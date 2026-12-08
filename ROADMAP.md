# Roadmap

## Foundation

### Language

- [x] Rust for both the compiler and the runtime.

### Development environment

- [x] Nix dev shell with Rust, the Windows target, MinGW-w64 as the linker, and Wine, so kita builds and runs from Linux.
- [x] Cargo workspace with the compiler and the runtime stub.
- [ ] Release profile tuned for a small stub (size optimisation, LTO, stripped symbols, `panic = "abort"`).
- [x] Manifest compiled into every `.exe`, enabling modern visual styles (Common Controls v6) and DPI awareness.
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

### Appearance

Only documented Windows APIs: the clickable controls are owner-drawn instead of relying on the undocumented dark theme for Win32 controls.

- [x] Mica title bar on Windows 11 22H2 and later, ignored silently elsewhere.
- [x] The system UI font (Segoe UI) on every control, instead of the legacy System font.
- [ ] Palette with light and dark colours, chosen from the user's theme (`AppsUseLightTheme`) and switched live on `WM_SETTINGCHANGE`.
- [ ] Dark title bar (`DWMWA_USE_IMMERSIVE_DARK_MODE`) and window background following the palette.
- [ ] Labels and text boxes coloured through `WM_CTLCOLORSTATIC` and `WM_CTLCOLOREDIT`.
- [ ] Owner-drawn push buttons, with normal, hover, pressed, disabled and focused states, looking the same on Windows 10 and 11.
- [ ] Owner-drawn checkboxes and radio buttons, when a page first needs them.
- [ ] Progress bar drawn with the palette.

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
