#![doc = "Running the built game as a child process."]

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[doc = "The path of the built executable, set by cargo for integration tests."]
const PROGRAM: &str = env!("CARGO_BIN_EXE_finger-of-fury");

#[doc = "Runs the game in `dir` and returns what it wrote, or None when it cannot be driven."]
pub(crate) fn attempt_in(dir: &Path, args: &[String], input: &[u8]) -> Option<String> {
    let mut child = Command::new(PROGRAM)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    child.stdin.as_mut()?.write_all(input).ok()?;
    let out = child.wait_with_output().ok()?;
    String::from_utf8(out.stdout).ok()
}
