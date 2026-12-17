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

- **The compiler**: a command-line tool (`kita build setup.lua`) that packs the script and the compressed files into a payload and appends it to the runtime stub. There is deliberately no GUI: installer scripts are written in any text editor.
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

- `cargo run -p kita -- setup.lua <source dir> setup.exe` builds the compiler (and the stub it embeds) and creates an installer, which `wine setup.exe` then runs. The stub can't be run on its own: it reads its script from its payload, and a stub built directly has none, so it exits before showing a window.
- `cargo clippy -p stub` and `cargo clippy -p kita` lint them.

The stub's `build.rs` embeds `kita.manifest` (through `resources.rc` and the `embed-resource` crate), which enables the modern common controls and per-monitor DPI awareness.

Wine draws controls with its own theme and doesn't support Mica, so real Windows is needed to check how the UI looks, as well as elevation prompts and antivirus behaviour.

Planned work is tracked in `ROADMAP.md`. Keep it updated as items are done or come up.
