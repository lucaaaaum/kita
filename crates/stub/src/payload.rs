use std::{
    env,
    fs::{self, File},
    io,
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
        let path = destination.join(name);

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut file = File::create(&path)?;
        io::copy(&mut entry, &mut file)?;
    }

    Ok(())
}
