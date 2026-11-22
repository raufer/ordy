// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes each file that the crate generates, `schemas/<shape>.v1.json` and `registry.v1.json`, from the code: the generator that `cargo xtask gen` runs.
//!
//! With no argument it writes each file that is not yet what the code
//! states. With `--check` it writes nothing, and names each file that it
//! would write. It prints on standard output one line for each file,
//! `wrote <path>` or `stale <path>`, each path from the folder it runs in,
//! and exits 1 when it printed `stale`. A command line that it does not
//! take, a word that is not Unicode among them, or a file that it cannot
//! read or write, is one line on standard error and exit 2.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

/// What the command line asks for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Write each stale file.
    Write,
    /// Write nothing, and name each stale file.
    Check,
}

#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this command's report is read by `cargo xtask gen` and by a person, and its failure is one line on standard error"
)]
fn main() -> ExitCode {
    let mut lines = Vec::new();
    let code = match run(&mut lines) {
        Ok(code) => code,
        Err(failed) => {
            let mut stderr = std::io::stderr().lock();
            return match writeln!(stderr, "error: {failed}") {
                Ok(()) | Err(_) => ExitCode::from(2),
            };
        }
    };
    let mut stdout = std::io::stdout().lock();
    for line in lines {
        if writeln!(stdout, "{line}").is_err() {
            return ExitCode::from(2);
        }
    }
    code
}

/// Does what the command line asks, puts each line to print in `lines`, and returns the exit.
fn run(lines: &mut Vec<String>) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let mode = match args.as_slice() {
        [] => Mode::Write,
        [flag] if flag.to_str() == Some("--check") => Mode::Check,
        _ => {
            let given: Vec<String> = args
                .iter()
                .map(|word| word.to_string_lossy().into_owned())
                .collect();
            return Err(format!(
                "the command line `{}` is not one this command takes: give nothing, or `--check`",
                given.join(" ")
            )
            .into());
        }
    };
    // The crate's own folder, named by a step of its own: the files below
    // are read from and written to two folders of it, its root, where the
    // registry lies, and `schemas/`.
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".")
        .canonicalize()?;
    let here = std::env::current_dir()?.canonicalize()?;
    let shown_folder = crate_folder.strip_prefix(&here).unwrap_or(&crate_folder);
    let mut stale = false;
    for file in importa_formats::generated() {
        let path = crate_folder.join(&file.path);
        let committed = match std::fs::read_to_string(&path) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        if committed.as_deref() == Some(file.text.as_str()) {
            continue;
        }
        let shown = shown_folder
            .join(&file.path)
            .to_string_lossy()
            .replace('\\', "/");
        match mode {
            Mode::Write => {
                std::fs::write(&path, &file.text)?;
                lines.push(format!("wrote {shown}"));
            }
            Mode::Check => {
                stale = true;
                lines.push(format!("stale {shown}"));
            }
        }
    }
    Ok(if stale {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
