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
    let entries = files::find_matching_files(&manifest)?;

    payload::write_payload(STUB, script, &entries, output)?;

    Ok(())
}
