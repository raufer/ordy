// SPDX-License-Identifier: MIT OR Apache-2.0
//! Prints the words that it was given as one JSON array, a stand-in for `importa` that only the tests of the specification's cases start.

use std::io::Write as _;
use std::process::ExitCode;

#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this stand-in's one line is read by the tests that start it, and only `main` writes it"
)]
fn main() -> ExitCode {
    let words: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    let mut stdout = std::io::stdout().lock();
    match writeln!(stdout, "{}", replay::cases::json(&words)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(2),
    }
}
