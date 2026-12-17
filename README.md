# kita

> [!WARNING]
> kita is a work in progress. It can't build a working installer yet, and the scripting API will change. See [ROADMAP.md](ROADMAP.md) for where it stands.

kita is a free framework for building Windows software installers. You describe your installer in a Lua script (the files to install, where they go, the wizard pages to show and any custom logic) and kita compiles it into a single `setup.exe`.

## Why kita

- **Modern tooling.** kita is written in Rust, and installers are scripted in Lua instead of a language of their own.
- **Small, native output.** The generated `setup.exe` runs on a fresh Windows install, with no runtime or DLLs to ship, and its wizard is built from native Windows controls, so it looks like a regular Windows app, dark mode and Mica included.
- **Windows only.** On macOS and Linux, software ships as `.dmg`, `.pkg` or through package managers, and a setup wizard is out of place. kita focuses on the one platform where users expect one.
- **Free to use**, including for commercial projects.

## How it works

kita is two programs:

- **The compiler**, `kita`, a command-line tool. It runs your script, gathers the files it names, compresses them and appends them, with the script, to the runtime stub. There is no GUI: scripts are written in any text editor.
- **The runtime stub**, the program inside every `setup.exe`. It reads its own payload, runs the script and shows the wizard.

A script looks like this:

```lua
kita.base = "build/Release"

kita.ignore("**/*.pdb")
kita.include("bin")
kita.include("config", { to = "etc" })
kita.include("README.txt")
```

Paths are relative to `kita.base`, itself relative to the script, and both includes and ignores accept globs.

## Building it

*Just use nix*: the dev shell brings stable Rust, the Windows target, MinGW-w64 as the linker, and Wine, so kita builds and runs from Linux.

```sh
nix develop
cargo run -p kita -- kita.lua setup.exe
wine setup.exe
```

The Windows target is the default in `.cargo/config.toml`, so `cargo` always cross-compiles, and `cargo run` starts the `.exe` under Wine. The compiler embeds the stub, so building `kita` builds both.

## Contributing

We **highly** recommend [direnv](https://direnv.net/) to load the dev shell automatically:

```sh
echo "use flake" > .envrc
direnv allow
```

Wine draws controls with its own theme and doesn't support Mica, so checking how the wizard looks, elevation prompts and antivirus behaviour needs real Windows.

Planned work lives in [ROADMAP.md](ROADMAP.md), and guidance for coding agents in [AGENTS.md](AGENTS.md).
