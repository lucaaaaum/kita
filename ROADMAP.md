# Roadmap

## Foundation

### Language

- [x] Rust for both the compiler and the runtime.

### Development environment

- [x] Nix dev shell with Rust, the Windows target, MinGW-w64 as the linker, and Wine, so kita builds and runs from Linux.
- [x] Cargo workspace with the compiler and the runtime stub.
- [x] Release profile tuned for a small stub (size optimisation, LTO, stripped symbols, `panic = "abort"`).
- [ ] Stub of at most 1 MB: a release `setup.exe` with an empty payload, including the script engine and the built-in pages. For comparison, NSIS adds about 34 KB to its payload, WiX's Burn aimed for under 256 KB, and Inno Setup adds about 1.5 MB with all its features.
- [x] Manifest compiled into every `.exe`, enabling modern visual styles (Common Controls v6) and DPI awareness.
- [x] CI that builds the compiler on Linux, for Linux and Windows, and lints it with clippy.
- [x] Release workflow: version tag and the compiler's binaries (Linux and Windows) on merge.
- [ ] Tests, run on a Windows runner.
- [ ] Decide how `window.rs` imports Win32 functions. Elsewhere, functions are called through their module (`env::var`, `output::rustc_env`) and only types are imported directly, but `window.rs` imports its Win32 functions directly (`CreateWindowExW`, `OpenClipboard`, …). Either keep that as an exception for the Win32 module, whose names are distinctive, or call them through their module (`DataExchange::OpenClipboard`) like the rest of the code.

## Scripting

- [x] Lua for installer scripts, through `mlua` with vendored Lua 5.4, which adds about 292 KB to the stub. JavaScript stays a possible second language later, behind the same scripting interface.
- [x] Embed the engine in the compiler and the runtime.
- [ ] Scripting API: installer metadata, files to install, pages, and hooks around each install step.
- [x] Error type shared by the wizard's callbacks, holding Windows and I/O errors, so callbacks return failures with `?` and the window reports them in one place.
- [x] Script errors in the shared error type, once a scripting engine is embedded.
- [x] Unexpected errors (a failed callback, or a script error the script didn't catch with `pcall`) reported in a task dialog (`TaskDialogIndirect`) instead of on stderr, which a GUI program doesn't have: a short message for the end user, the full error behind the dialog's "See details" toggle, and a button that copies it to the clipboard.
- [ ] Panics (bugs in kita itself) reported in the same task dialog, through a panic hook (`std::panic::set_hook`), which still runs with `panic = "abort"`, so the installer never disappears without a message.

### Remote sources

Files that don't sit next to `kita.lua`, so it can also live outside the project it packages. A source is used as `from` in `kita.include`, so includes and ignores apply to it as to local files. The author chooses, per source, when it's fetched:

- **At install**: the payload only records the source, and `setup.exe` fetches it on the user's machine, keeping the installer small and the files up to date.
- **Embedded**: `kita build` fetches it and the files go into the payload, so `setup.exe` works offline.

Every kind of source supports both modes. Fetching at install is the default, except for clone-and-build, which is embedded by default since building usually needs tools the user's machine doesn't have. Whatever is downloaded, cloned or built is deleted afterwards, leaving only the installed files.

- [ ] Files downloaded over HTTP (a GET request), from any URL, not only git hosts. Needed before v0.1.0, at least at install time, the way most modern installers work.
- [ ] Cloning a git repository at a branch, tag or commit, without building it, for projects that commit their binaries.
- [ ] Cloning a git repository and running a build command in it before the includes and ignores are applied. At install time this needs the build toolchain on the user's machine, so it suits only some installers, but it's the author's choice.
- [ ] Release assets from GitHub and other git hosts, picked by tag, ref or commit.
- [ ] A `kita new` template for a `kita.lua` kept outside the project's repository, built on these sources.

## Compiler

- [ ] `kita build kita.lua` command that turns a script into a single `setup.exe`.
- [ ] Command-line interface built on clap (subcommands, flags, generated help, shell completions), replacing the temporary positional arguments.
- [ ] `kita new <template>` command that writes a starter `kita.lua` for a common kind of project (`kita new dotnet`, `kita new go`, …), with the usual build output folder already set as `from` and the usual debug files ignored. The templates are embedded in the `kita` binary, like the stub.
- [ ] Polished terminal output, in the spirit of Charm's tools: coloured help, readable logs, progress bars while compressing, and rich error reports. Candidates to evaluate: indicatif for progress, miette for errors.
- [x] The runtime stub embedded in the `kita` binary (`include_bytes!`), so users never build or point to it. The compiler crate's `build.rs` builds the stub first, in its own target directory so the nested Cargo doesn't wait on the outer one's lock.
- [x] Embedded stub following the build profile, so a release build of `kita` embeds a release stub.
- [x] Payload format: the compressed files and the script, appended to the runtime stub. The files to install sit under `files/` and kita's own data under `kita/` (the script as `kita/kita.lua`), so no file name chosen by a developer can collide with kita's.
- [x] Zip as the first payload format. A zip keeps its central directory at the end, so one appended to the stub can still be read as a zip, the way classic self-extracting archives work.
- [ ] Compression format. Zip compresses each file on its own, so a solid format such as 7z may compress better later. Every format the compiler can write must also be readable by the stub, which adds to the size of every `setup.exe`, so formats are added only when needed. The payload code sits behind a small module in each crate, and becomes a trait once a second format exists. Rar is excluded: the format is proprietary and its license doesn't allow creating archives.
- [ ] Errors that point to the line in the script that caused them.

## Runtime

### Wizard

- [ ] Main window with a banner, a page area and Back/Next/Cancel buttons, built from native Windows controls.
- [ ] Built-in pages: welcome, license, install directory, progress and finish.
- [ ] Custom pages defined by the script.
- [ ] Translations of kita's built-in texts (pages, buttons, the error dialog), currently in English only, picked from the user's Windows display language, with English as the fallback. Scripts can provide translations for their own texts.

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

## Before v0.1.0

A review pass over the whole codebase before the first release.

- [ ] Memory and resource leaks: every allocation, handle and lock is released on every path, including error paths (for example the clipboard block when `GlobalLock` fails).
- [ ] Bugs: a review of the `unsafe` code in particular, and tests for the parts that can be tested on Linux.
- [ ] Performance: compression and extraction speed with large payloads, the cost of `opt-level = "z"` on decompression, and the stub's startup time.
- [ ] Size: the stub still within the 1 MB goal, with `opt-level = "z"` and `"s"` compared again.
- [ ] Behaviour on real Windows 10 and 11: appearance, elevation prompts, and antivirus false positives.
- [ ] Documentation: a README with installation, a first script, and the scripting API.

## Later

These come after v0.1.0.

- [ ] Installing onto a remote Linux server from the Windows machine running the installer.
- [ ] Importer for Inno Setup scripts (`kita import setup.iss`), to help existing Inno projects move to kita. It turns the declarative sections (`[Setup]`, `[Files]`, `[Icons]`, `[Registry]`, …) into a kita Lua script and marks the Pascal Script in `[Code]` for manual porting. Running Pascal Script itself is out of scope: Inno's code calls its own API (`WizardForm`, `CurStepChanged`, `ExpandConstant`, …), so supporting the language alone wouldn't let those scripts run.
