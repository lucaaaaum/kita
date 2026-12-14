use std::{env, path::Path, process::ExitCode};

mod payload;

fn main() -> ExitCode {
    const STUB: &[u8] = include_bytes!(env!("KITA_STUB"));

    let args: Vec<String> = env::args().collect();
    let [_, script, source_dir, output] = args.as_slice() else {
        eprintln!("usage: kita <setup.lua> <source dir> <output.exe>");
        return ExitCode::FAILURE;
    };

    let result = payload::write_payload(
        STUB,
        Path::new(script),
        Path::new(source_dir),
        Path::new(output),
    );
    if let Err(error) = result {
        eprintln!("error: {error}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
