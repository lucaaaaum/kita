use std::process::Command;

use build_rs::{input, output};

fn main() {
    output::rerun_if_changed("../stub");

    let cargo = input::cargo();
    let out_dir = input::out_dir();
    let profile = input::profile();
    let target_dir = out_dir.join("stub-target");

    let mut command = Command::new(cargo);
    command
        .args(["build", "-p", "stub", "--target", "x86_64-pc-windows-gnu"])
        .arg("--target-dir")
        .arg(&target_dir);
    if profile == "release" {
        command.arg("--release");
    }
    let status = command
        .status()
        .expect("failed to execute cargo build for the stub");
    assert!(status.success(), "building the stub failed");

    let stub_path = target_dir
        .join("x86_64-pc-windows-gnu")
        .join(&profile)
        .join("stub.exe");

    output::rustc_env("KITA_STUB", stub_path.to_str().unwrap());
}
