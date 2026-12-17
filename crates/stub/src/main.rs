#![windows_subsystem = "windows"]

mod error;
mod payload;
mod window;

use std::{path::Path, process::ExitCode};

use window::Window;

use crate::error::Result;

fn main() -> ExitCode {
    if let Err(error) = run() {
        let _ = window::show_error(None, &error.to_string());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run() -> Result<()> {
    let lua = mlua::Lua::new();
    let kita = lua.create_table()?;
    let noop = lua.create_function(|_, _: mlua::MultiValue| Ok(()))?;
    kita.set("include", noop.clone())?;
    kita.set("ignore", noop)?;
    lua.globals().set("kita", kita)?;
    let script = payload::read_script()?;
    lua.load(script).set_name("@kita.lua").exec()?;

    let window = Window::new("kita")?;
    window.add_button("Hello, world!", 16, 16, 200, 32, |_window| {
        println!("Hello, world!");
        Ok(())
    })?;
    window.add_button("Goodbye, world!", 232, 16, 200, 32, |window| {
        window.close()?;
        Ok(())
    })?;
    window.add_button("Install", 16, 64, 200, 32, |window| {
        payload::extract_payload(Path::new("extracted"))?;
        window.close()?;
        Ok(())
    })?;
    window.add_button("Panic", 232, 64, 200, 32, |_window| {
        panic!("This is a test panic!");
    })?;
    window.add_button("Error", 16, 112, 200, 32, |_window| {
        Err(std::io::Error::other("test error").into())
    })?;

    window.run()?;

    Ok(())
}
