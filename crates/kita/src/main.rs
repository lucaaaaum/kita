use std::{env, path::Path, process::ExitCode};

mod files;
mod payload;
mod script;

fn main() -> ExitCode {
    const STUB: &[u8] = include_bytes!(env!("KITA_STUB"));

    let args: Vec<String> = env::args().collect();
    let [_, script, output] = args.as_slice() else {
        eprintln!("usage: kita <kita.lua> <output.exe>");
        return ExitCode::FAILURE;
    };

    let script = Path::new(script);

    let manifest = match script::run(script) {
        Ok(manifest) => manifest,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };

    let ignores = match files::build_ignore_set(&manifest.ignores) {
        Ok(ignores) => ignores,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };

    let base = script.parent().unwrap_or(Path::new(""));

    let mut entries = Vec::new();
    for include in &manifest.includes {
        match files::find_matching_files(base, include) {
            Ok(found) => entries.extend(found),
            Err(error) => {
                eprintln!("error: {error}");
                return ExitCode::FAILURE;
            }
        }
    }

    entries.retain(|entry| {
        let relative = entry.source.strip_prefix(base).unwrap_or(&entry.source);
        !ignores.is_match(relative)
    });

    let result = payload::write_payload(STUB, script, &entries, Path::new(output));
    if let Err(error) = result {
        eprintln!("error: {error}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
