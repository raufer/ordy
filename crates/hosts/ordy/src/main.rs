// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program `ordy`: it composes the command tree with the process's command line and variables, writes the one output, and holds no logic.
//!
//! This is the one place that writes to standard output or standard error
//! (OUT-001). It composes the engine from its adapters, the working trees
//! of git's repositories as the user that the process's variables name and
//! Ruff's parser, and hands the command tree over that engine the words
//! after the program's name, the value of the variable that asks for a form
//! and its own version, the one that its manifest states. It writes the text
//! that comes back to the stream that the answer names, and exits with the
//! answer's status. A write that the system refuses, as to a pipe whose
//! reader has gone, is one note on standard error when that can be written,
//! and exit `1`. A stream that was closed, or that cannot be written to, when
//! the program started is not detected: the standard library reports a write
//! to it as done.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

/// Runs the program, and returns the exit status: the answer's own, or `1` when the answer could not be written.
#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this is the one writer of the one output, and of the one note of a write that failed"
)]
fn main() -> ExitCode {
    let words: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    let setting = std::env::var_os(cli::OUTPUT).map(|value| value.to_string_lossy().into_owned());
    let variable = |name: &str| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let user = tree_git::User::found_by(
        variable("HOME").or_else(|| variable("USERPROFILE")),
        variable("XDG_CONFIG_HOME"),
        variable("GIT_CONFIG_GLOBAL"),
    );
    let engine = run::Building::new(run::Outside {
        trees: tree_git::Repositories::of(user),
        parser: parse_ruff::Ruff,
    });
    let answered = cli::answer(
        &cli::tree(Arc::new(engine)),
        &words,
        setting.as_deref(),
        env!("CARGO_PKG_VERSION"),
    );
    let text = answered.text();
    let written = match answered.stream() {
        cli::Stream::Output => {
            let mut stdout = std::io::stdout().lock();
            stdout
                .write_all(text.as_bytes())
                .and_then(|()| stdout.flush())
        }
        cli::Stream::Error => {
            let mut stderr = std::io::stderr().lock();
            stderr
                .write_all(text.as_bytes())
                .and_then(|()| stderr.flush())
        }
    };
    match written {
        Ok(()) => ExitCode::from(answered.exit()),
        Err(failed) => {
            let mut stderr = std::io::stderr().lock();
            let _ = writeln!(stderr, "note: `ordy` could not write its output: {failed}.");
            ExitCode::from(1)
        }
    }
}
