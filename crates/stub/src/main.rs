#![windows_subsystem = "windows"]

mod window;

use window::Window;

fn main() -> windows::core::Result<()> {
    let window = Window::new("kita")?;
    window.run()
}
