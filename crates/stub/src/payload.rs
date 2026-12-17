use std::{
    env,
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

use zip::ZipArchive;

pub fn extract_payload(destination: &Path) -> io::Result<()> {
    let exe = File::open(env::current_exe()?)?;
    let mut archive = ZipArchive::new(exe)?;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;

        let Some(name) = entry.enclosed_name() else {
            let raw_name = entry.name()?;
            return Err(io::Error::other(format!(
                "unsafe path in payload: {raw_name}"
            )));
        };
        let Ok(name) = name.strip_prefix("files") else {
            continue;
        };
        let path = destination.join(name);

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut file = File::create(&path)?;
        io::copy(&mut entry, &mut file)?;
    }

    Ok(())
}

pub fn read_script() -> io::Result<String> {
    let exe = File::open(env::current_exe()?)?;
    let mut archive = ZipArchive::new(exe)?;

    let mut entry = archive.by_name("kita/setup.lua")?;
    let mut script = String::new();
    entry.read_to_string(&mut script)?;

    Ok(script)
}
