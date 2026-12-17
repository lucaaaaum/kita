use std::{
    error::Error,
    fs,
    path::{Component, Path, PathBuf},
};

use globset::{Glob, GlobBuilder, GlobSetBuilder};

use crate::script::{Include, Manifest};

#[derive(Debug)]
pub struct Entry {
    pub source: PathBuf,
    pub destination: PathBuf,
}

/// Finds the files the script includes and doesn't ignore, under the base
/// folder (`kita.base`, or the folder `kita.lua` is in), and works out where
/// each one is installed.
pub fn find_matching_files(manifest: &Manifest) -> Result<Vec<Entry>, Box<dyn Error>> {
    let base = &manifest.base;

    // Every pattern is relative to `base`, so an include's `from` is put in
    // front of its path.
    let mut includes = GlobSetBuilder::new();
    for include in &manifest.includes {
        let from = from_prefix(include)?;
        let path = if from.is_empty() {
            include.path.clone()
        } else {
            format!("{from}/{}", include.path)
        };
        includes.add(to_glob(base, &path)?);
    }
    let includes = includes.build()?;

    let mut ignores = GlobSetBuilder::new();
    for ignore in &manifest.ignores {
        ignores.add(to_glob(base, ignore)?);
    }
    let ignores = ignores.build()?;

    let mut entries = Vec::new();
    let mut matched = vec![false; manifest.includes.len()];
    for source in list_files_in_dir(base)? {
        let relative = source
            .strip_prefix(base)
            .expect("listed paths start with the base folder");
        // An include counts as matched even when its files are all ignored:
        // the "no files found" check is there to catch a mistyped path.
        let indices = includes.matches(relative);
        for &index in &indices {
            matched[index] = true;
        }
        if ignores.is_match(relative) {
            continue;
        }

        for index in indices {
            let include = &manifest.includes[index];
            let from = from_prefix(include)?;
            let inside = relative
                .strip_prefix(&from)
                .expect("a matched path starts with its include's `from`");
            let to = Path::new(include.to.as_deref().unwrap_or(""));
            entries.push(Entry {
                source: source.clone(),
                destination: to.join(inside),
            });
        }
    }

    if let Some(index) = matched.iter().position(|&matched| !matched) {
        let path = &manifest.includes[index].path;
        return Err(format!("include \"{path}\": no files found").into());
    }
    Ok(entries)
}

/// Turns a path from the script into a glob: a folder means everything inside
/// it, and `*` doesn't cross a `/` (only `**` does).
fn to_glob(base: &Path, path: &str) -> Result<Glob, globset::Error> {
    let mut pattern = path.to_string();
    if base.join(path).is_dir() {
        pattern.push_str("/**");
    }
    GlobBuilder::new(&pattern).literal_separator(true).build()
}

/// An include's `from`, written as a glob prefix: `/`-separated, without `.`
/// parts or a trailing `/`, and empty when there's no `from`. Only one folder
/// (the base) is walked, so `from` can't point outside it.
fn from_prefix(include: &Include) -> Result<String, String> {
    let Some(from) = &include.from else {
        return Ok(String::new());
    };

    let mut parts = Vec::new();
    for component in Path::new(from).components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy()),
            Component::CurDir => {}
            _ => {
                return Err(format!(
                    "include \"{}\": `from = \"{from}\"` must be a folder inside the base folder",
                    include.path
                ));
            }
        }
    }
    Ok(parts.join("/"))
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
