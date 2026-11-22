// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes each hub's first line and map from the parts under it: the hubs' generator, which `cargo xtask gen` runs.
//!
//! With no argument it writes each hub whose generated lines are not what
//! the tree gives. With `--check` it writes nothing, and names each such
//! hub. It prints on standard output one line for each hub, `wrote <path>`
//! or `stale <path>`, each path from the repository's top, where it runs,
//! and exits 1 when it printed `stale`. A command line that it does not
//! take, a word that is not Unicode among them, a tree that it cannot read,
//! a hub that it cannot write or a stale hub that is a symbolic link, which
//! it never writes through, is one line on standard error and exit 2.
//!
//! It reads its command line and the tree, and no more: what it writes and
//! what it reports is `xtask::stages::guides::generated::report`, the code
//! that the lints on hubs read a hub's generated lines with.

use std::io::Write as _;
use std::process::ExitCode;

use xtask::context::Context;
use xtask::r#gen::command::Mode;
use xtask::stages::guides::generated;
use xtask::stages::guides::tree::Tree;
use xtask::system::OsSystem;

#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this command's report is read by `cargo xtask gen` and by a person, and its failure is one line on standard error"
)]
fn main() -> ExitCode {
    let report = match run() {
        Ok(report) => report,
        Err(failed) => {
            let mut stderr = std::io::stderr().lock();
            return match writeln!(stderr, "error: {failed}") {
                Ok(()) | Err(_) => ExitCode::from(2),
            };
        }
    };
    let mut stdout = std::io::stdout().lock();
    for line in &report.lines {
        if writeln!(stdout, "{line}").is_err() {
            return ExitCode::from(2);
        }
    }
    ExitCode::from(report.exit)
}

/// Reads the command line and the tree, and does what the command line asks.
fn run() -> Result<generated::Report, String> {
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
    generated::report(&tree, &context, &system, mode)
}
