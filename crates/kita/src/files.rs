use std::{
    fs, io,
    path::{Path, PathBuf},
};

use globset::{Glob, GlobSet, GlobSetBuilder};

use crate::script::Include;

#[derive(Debug)]
pub struct Entry {
    pub source: PathBuf,
    pub destination: PathBuf,
}

pub fn find_matching_files(base: &Path, include: &Include) -> io::Result<Vec<Entry>> {
    let source = base.join(&include.path);
    if !source.exists() {
        return Err(io::Error::other(format!(
            "include \"{}\": not found",
            include.path
        )));
    }
    let Some(name) = source.file_name() else {
        return Err(io::Error::other(format!(
            "include \"{}\": has no name",
            include.path
        )));
    };
    let destination = Path::new(include.to.as_deref().unwrap_or("")).join(name);

    if !source.is_dir() {
        return Ok(vec![Entry {
            source,
            destination,
        }]);
    }

    let mut entries = Vec::new();
    for file in list_files_in_dir(&source)? {
        let relative = file
            .strip_prefix(&source)
            .expect("listed paths start with the folder");
        let file_destination = destination.join(relative);
        entries.push(Entry {
            source: file,
            destination: file_destination,
        });
    }
    Ok(entries)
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

pub fn build_ignore_set(patterns: &[String]) -> Result<GlobSet, globset::Error> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(Glob::new(pattern)?);
    }
    builder.build()
}
