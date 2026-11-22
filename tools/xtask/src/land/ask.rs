// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads what the command line of `land` asks: one pull request's number,
//! and whether it is landed or only judged.

use crate::args::refused;
use crate::finding::ToolFailure;

/// The instruction that every refused command line of `land` gets.
const USAGE: &str = "Run `cargo xtask land --check <number>` to judge a pull request, or `cargo xtask land <number>` to judge it and land it.";

/// Names what `land` does with its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Judges, and merges nothing.
    Check,
    /// Judges, and merges what nothing holds.
    Land,
}

/// Holds what the command line of `land` asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The pull request's number.
    pub number: u64,
    /// Whether it is landed or only judged.
    pub mode: Mode,
}

/// Reads the arguments that follow `cargo xtask land`: one number, and
/// `--check` at most once, in either order.
///
/// # Errors
///
/// Returns a [`ToolFailure`] of `xtask` that names the word it cannot read.
pub fn parse(rest: &[String]) -> Result<Ask, ToolFailure> {
    let mut number = None;
    let mut mode = Mode::Land;
    for word in rest {
        match (word.as_str(), number) {
            ("--check", _) if mode == Mode::Check => {
                return Err(refused("`--check` is given twice.", USAGE));
            }
            ("--check", _) => mode = Mode::Check,
            (given, None) if !given.starts_with('-') => {
                number = Some(numbered(given)?);
            }
            (given, Some(first)) if !given.starts_with('-') => {
                return Err(refused(
                    &format!("`land` takes one pull request, and `{given}` follows `{first}`."),
                    USAGE,
                ));
            }
            (other, _) => {
                return Err(refused(
                    &format!("`land` takes no argument `{other}`."),
                    USAGE,
                ));
            }
        }
    }
    let Some(number) = number else {
        return Err(refused("`land` is given no pull request.", USAGE));
    };
    Ok(Ask { number, mode })
}

/// Reads a pull request's number: digits alone, and not zero.
fn numbered(word: &str) -> Result<u64, ToolFailure> {
    let digits = !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit());
    match word.parse::<u64>() {
        Ok(number) if digits && number > 0 => Ok(number),
        Ok(_) | Err(_) => Err(refused(
            &format!("`{word}` is no pull request's number."),
            USAGE,
        )),
    }
}
