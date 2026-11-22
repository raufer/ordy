// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes `CHANGELOG.md` from the entries of the releases: the changelog's generator, which `cargo xtask gen` runs.
//!
//! With no argument it writes the page where the tree's is not what the
//! entries under `releases/` give. With `--check` it writes nothing, and
//! names the page when it is stale. It prints on standard output `wrote
//! CHANGELOG.md` or `stale CHANGELOG.md`, the path from the repository's
//! top, where it runs, and exits 1 when it printed `stale`. With no entry
//! it writes nothing and prints nothing. A command line that it does not
//! take, a word that is not Unicode among them, a tree that it cannot read,
//! an entry that does not read, a page that it cannot write or a page that
//! is a symbolic link, which it never writes through, is one line on
//! standard error and exit 2.
//!
//! It reads its command line and the tree, and no more: what it writes and
//! what it reports is `xtask::changelog::release::page::report`, the code
//! that `cargo xtask release` writes the page with and that `CHANGE-003`
//! reads it with.

use std::io::Write as _;
use std::process::ExitCode;

use xtask::changelog::release::page;
use xtask::context::Context;
use xtask::r#gen::command::Mode;
use xtask::stages::guides::generated::Report;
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
fn run() -> Result<Report, String> {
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
    page::report(&context.root, &system, mode)
}
