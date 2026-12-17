use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

use zip::{ZipWriter, write::SimpleFileOptions};

use crate::files::Entry;

pub fn write_payload(
    stub: &[u8],
    script: &Path,
    entries: &[Entry],
    output: &Path,
) -> std::io::Result<()> {
    let mut output_file = File::create(output)?;
    output_file.write_all(stub)?;

    let mut zip = ZipWriter::new(output_file);
    let options = SimpleFileOptions::default();

    zip.start_file("kita/setup.lua", options)?;
    zip.write_all(&fs::read(script)?)?;

    for entry in entries {
        zip.start_file_from_path(Path::new("files").join(&entry.destination), options)?;

        let mut file = File::open(&entry.source)?;
        io::copy(&mut file, &mut zip)?;
    }

    zip.finish()?;
    Ok(())
}
