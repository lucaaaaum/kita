#![windows_subsystem = "windows"]

mod window;

use window::Window;

fn main() -> windows::core::Result<()> {
    let window = Window::new("kita")?;
    window.add_button("Hello, world!", 16, 16, 200, 32, || {
        println!("Hello, world!")
    })?;
    window.run()
}
