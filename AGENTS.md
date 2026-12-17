# AGENTS.md

Guidance for AI coding agents working in this repository.

## Project

**kita** is a free framework for building Windows software installers. Developers describe their installer in a script (the files to install, where they go, the wizard pages to show, and any custom logic) and kita compiles it into a single `setup.exe`.

Its goals:

- **Windows only.** On macOS and Linux, a wizard installer is out of place: software there ships as `.dmg`/`.pkg` or through package managers. kita focuses on the one platform where users expect a setup wizard.
- **Small, native output.** The generated `setup.exe` must run on a fresh Windows install with no runtime or DLLs to ship, and look like a regular Windows app.
- **Modern tooling.** Rust for the implementation, and a mainstream scripting language for installer logic.
- **Free to use**, including for commercial projects.

## Architecture

Two programs, both in Rust:

- **The compiler**: a command-line tool (`kita build kita.lua`) that packs the script and the compressed files into a payload and appends it to the runtime stub. There is deliberately no GUI: installer scripts are written in any text editor.
- **The runtime stub**: the program inside every `setup.exe`. It reads its own payload, runs the script and shows the wizard. The wizard is built directly on the Win32 API (through the `windows` crate) with native controls, not with a GUI toolkit. The `unsafe` window and control code stays in one module, and the rest of the code goes through a safe wrapper over it.

Installer scripts are written in **Lua and/or JavaScript**. Which one (or both) has not been decided yet, so keep the scripting layer behind an interface.

The repository is a Cargo workspace with two crates: `crates/kita` (the compiler, still a placeholder) and `crates/stub` (the runtime).

### The stub's window module

`crates/stub/src/window.rs` is the `unsafe` Win32 module. Its structure:

- **`Window`** (public) is a thin wrapper around the main window's `HWND`, used by the rest of the code to build and run the window (`new`, `add_button`, `run`).
- **`WindowState`** (private) lives on the heap, and a pointer to it is stored in the window's `GWLP_USERDATA` slot. It holds what message handling needs, such as the buttons and their callbacks.
- **`window_proc`** is only a bridge: it finds the `WindowState` through the slot, hands the message to `WindowState::handle_message`, and frees the state on `WM_NCDESTROY`, the window's last message.

Window procedures are re-entered on the same thread whenever a handler runs a modal loop (a message box, a dialog) or sends a message. Because of that:

- `window_proc` only ever creates shared references (`&WindowState`), never `&mut`.
- State that changes lives in `RefCell`s, and each borrow is kept short.
- Callbacks (`Rc<dyn Fn()>`) are cloned out of their `RefCell` and called only after the borrow is released, so whatever they trigger can borrow the state again.

### Appearance

Only documented Windows APIs are used, including for dark mode: the clickable controls are to be owner-drawn rather than themed through the undocumented `uxtheme.dll` dark mode. The planned steps are in `ROADMAP.md`. Mica (`DWMWA_SYSTEMBACKDROP_TYPE`) is applied when available and silently skipped elsewhere.

## Development

Development happens on Linux, cross-compiling for Windows. `nix develop` (or direnv, through `.envrc`) gives a shell with stable Rust, MinGW-w64 as the linker, and Wine. The Windows target (`x86_64-pc-windows-gnu`) is set as the default in `.cargo/config.toml`, so cargo and rust-analyzer always build for Windows, and `cargo run` starts the `.exe` under Wine, with Wine's state in `.wine/` at the repo root.

- `cargo run -p kita -- kita.lua setup.exe` builds the compiler (and the stub it embeds) and creates an installer, which `wine setup.exe` then runs. The stub can't be run on its own: it reads its script from its payload, and a stub built directly has none, so it exits before showing a window.
- `cargo clippy -p stub` and `cargo clippy -p kita` lint them.

The stub's `build.rs` embeds `kita.manifest` (through `resources.rc` and the `embed-resource` crate), which enables the modern common controls and per-monitor DPI awareness.

Wine draws controls with its own theme and doesn't support Mica, so real Windows is needed to check how the UI looks, as well as elevation prompts and antivirus behaviour.

### Nix

`flake.nix` only wires things together; the rest lives in `nix/`: `windows.nix` (MinGW-w64 and the cargo settings for the Windows target, shared by the shells and the packages), `shells/` (the dev shell and a lean `ci` shell for clippy) and `packages/`. `nix build .#kita` builds a static (musl) `kita` for the current Linux system, and `nix build .#kita-windows` cross-compiles `kita.exe`. Both use rust-overlay's toolchain for the build machine, so nothing is compiled from source beyond kita itself: keep it that way, since CI builds from scratch on every PR. nixpkgs makes `zstd-sys` link the system zstd, which is a DLL on Windows, so the package unsets `ZSTD_SYS_USE_PKG_CONFIG` to link the bundled copy statically.

### Branches and releases

The repository follows Git Flow without a `develop` branch. Work for a version gathers in `release/vX.Y.Z`, branched from `main`, through ordinary PRs; urgent fixes go in `hotfix/vX.Y.Z`, branched from `main`. `main` only takes those two kinds of branch, and every merge into it is a release. From 1.0 on, a major that still needs fixes after the next one is out gets a `support/vN` branch, cut from the parent of its latest tag (the merge commit, so the branch stays `dev`), which only takes `hotfix/vN.Y.Z` branches created from it; 0.x gets none. Never bump a version by hand: the branch name is the version.

- `.github/scripts/release-version.sh` holds the release rules: `main` takes `release/` and `hotfix/` branches of a version greater than every tag, `support/vN` (N ≥ 1) only `hotfix/vN.Y.Z` of a version greater than every `vN.*` tag. It prints the version, the previous tag of the line (where release notes start) and whether the release is the latest, as step outputs.
- `.github/workflows/ci.yml` runs on every PR: `nix build .#kita` on `x86_64-linux` and `aarch64-linux` and `nix build .#kita-windows` (so a release never builds a system for the first time after its tag is out) and clippy with warnings denied through `nix develop .#ci`, both skipped when the PR only changes Markdown files at the root, and, for PRs into `main` or `support/vN`, the release rules. The skips happen inside the jobs, not through `paths-ignore`, so the checks a ruleset requires are always reported.
- `.github/workflows/release.yml` runs when such a PR is merged: it checks the release rules again, commits the version into `nix/packages/kita/default.nix` on a commit of its own, off the merged branch, tags that commit `vX.Y.Z` (so a flake pinned to the tag builds that version, while the branch stays `dev`), builds `kita` for `x86_64-linux` and `aarch64-linux` and `kita.exe` for `x86_64-windows`, and publishes the GitHub release with them and notes generated from the PRs merged since the line's previous tag, marked as the latest release only when it went into `main`.

Planned work is tracked in `ROADMAP.md`. Keep it updated as items are done or come up.
