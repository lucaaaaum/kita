use std::{env, path::Path, process::ExitCode};

mod payload;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let [_, stub, source_dir, output] = args.as_slice() else {
        eprintln!("usage: kita <stub.exe> <source dir> <output.exe>");
        return ExitCode::FAILURE;
    };

    let result = payload::write_payload(Path::new(stub), Path::new(source_dir), Path::new(output));
    if let Err(error) = result {
        eprintln!("error: {error}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
