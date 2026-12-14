use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

use zip::{ZipWriter, write::SimpleFileOptions};

pub fn write_payload(
    stub: &[u8],
    script: &Path,
    source_dir: &Path,
    output: &Path,
) -> std::io::Result<()> {
    let mut output_file = File::create(output)?;
    output_file.write_all(stub)?;

    let mut zip = ZipWriter::new(output_file);
    let options = SimpleFileOptions::default();

    zip.start_file("kita/setup.lua", options)?;
    zip.write_all(&fs::read(script)?)?;

    for path in list_files_in_dir(source_dir)? {
        let name = path
            .strip_prefix(source_dir)
            .expect("listed paths always start with the source directory");
        let name = Path::new("files").join(name);
        zip.start_file_from_path(name, options)?;

        let mut file = File::open(&path)?;
        io::copy(&mut file, &mut zip)?;
    }

    zip.finish()?;
    Ok(())
}

fn list_files_in_dir(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut entries: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            entries.extend(list_files_in_dir(&path)?);
        } else {
            entries.push(path);
        }
    }
    Ok(entries)
}
