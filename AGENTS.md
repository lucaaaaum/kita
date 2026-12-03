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

## Development

Development happens on Linux, cross-compiling for Windows. `nix develop` gives a shell with stable Rust (with the `x86_64-pc-windows-gnu` target), MinGW-w64 as the linker, and Wine. In that shell, the Windows target is cargo's default, and `cargo run` starts the `.exe` under Wine, with Wine's state in `.wine/` at the repo root. Real Windows is still needed now and then to check visual styles, elevation prompts and antivirus behaviour.

There is no code yet. Planned work is tracked in `ROADMAP.md`. Keep it updated as items are done or come up.
