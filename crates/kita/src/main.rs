use std::{env, error::Error, path::Path, process::ExitCode};

mod files;
mod payload;
mod script;

const STUB: &[u8] = include_bytes!(env!("KITA_STUB"));

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let [_, script, output] = args.as_slice() else {
        eprintln!("usage: kita <kita.lua> <output.exe>");
        return ExitCode::FAILURE;
    };

    if let Err(error) = run(Path::new(script), Path::new(output)) {
        eprintln!("error: {error}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn run(script: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let manifest = script::run(script)?;
    let ignores = files::build_ignore_set(&manifest.ignores)?;

    let base = script.parent().unwrap_or(Path::new(""));

    let mut entries = Vec::new();
    for include in &manifest.includes {
        entries.extend(files::find_matching_files(base, include)?);
    }

    entries.retain(|entry| {
        let relative = entry.source.strip_prefix(base).unwrap_or(&entry.source);
        !ignores.is_match(relative)
    });

    payload::write_payload(STUB, script, &entries, output)?;

    Ok(())
}
