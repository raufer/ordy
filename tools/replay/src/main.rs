// SPDX-License-Identifier: MIT OR Apache-2.0
//! Compares the engine's answers with an oracle's: the program that runs [`replay::command::run`] on the process's own words and files.

use std::io::Write as _;
use std::process::ExitCode;

#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this program's report is read by a person, and only `main` writes it"
)]
fn main() -> ExitCode {
    let words: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    let ran = replay::command::run(&words, &|path| {
        std::fs::read_to_string(path).map_err(|error| error.to_string())
    });
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    let wrote = ran
        .out
        .iter()
        .try_for_each(|line| writeln!(stdout, "{line}"))
        .and_then(|()| {
            ran.err
                .iter()
                .try_for_each(|line| writeln!(stderr, "{line}"))
        });
    match wrote {
        Ok(()) => ExitCode::from(ran.exit),
        Err(_) => ExitCode::from(2),
    }
}
