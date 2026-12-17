#![windows_subsystem = "windows"]

mod error;
mod payload;
mod window;

use std::path::Path;

use window::Window;

fn main() -> windows::core::Result<()> {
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
    window.run()
}
