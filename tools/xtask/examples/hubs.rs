// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes each hub's first line and map from the parts under it: the hubs' generator, which `cargo xtask gen` runs.
//!
//! With no argument it writes each hub whose generated lines are not what
//! the tree gives. With `--check` it writes nothing, and names each such
//! hub. It prints on standard output one line for each hub, `wrote <path>`
//! or `stale <path>`, each path from the repository's top, where it runs,
//! and exits 1 when it printed `stale`. A command line that it does not
//! take, a word that is not Unicode among them, a tree that it cannot read
//! or a hub that it cannot write is one line on standard error and exit 2.
//!
//! It finds the hubs, reads what is under them and writes their lines with
//! `xtask::stages::guides`, the code that the lints on hubs read them with.

use std::io::Write as _;
use std::process::ExitCode;

use xtask::context::Context;
use xtask::stages::guides::generated;
use xtask::stages::guides::tree::{Tree, hub_path};
use xtask::system::{OsSystem, System};

/// What the command line asks for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Write each stale hub.
    Write,
    /// Write nothing, and name each stale hub.
    Check,
}

#[expect(
    clippy::disallowed_methods,
    reason = "this command's report is read by `cargo xtask gen` and by a person, and its failure is one line on standard error"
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
fn run(lines: &mut Vec<String>) -> Result<ExitCode, String> {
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
            ));
        }
    };
    let system = OsSystem;
    let context = Context::load(&system).map_err(|failed| failed.to_string())?;
    let tree = Tree::read(&context, &system).map_err(|failed| failed.to_string())?;
    for (folder, text) in generated::stale(&tree) {
        let path = hub_path(&folder);
        match mode {
            Mode::Write => {
                system
                    .write(&context.root.join(&path), &text)
                    .map_err(|why| format!("the hub `{path}` cannot be written: {why}"))?;
                lines.push(format!("wrote {path}"));
            }
            Mode::Check => lines.push(format!("stale {path}")),
        }
    }
    Ok(match mode {
        Mode::Check if !lines.is_empty() => ExitCode::from(1),
        Mode::Check | Mode::Write => ExitCode::SUCCESS,
    })
}
