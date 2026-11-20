// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program `importa`: the composition root of the workspace's crates.
//!
//! It holds no logic. No crate stands below it, so it composes nothing,
//! reads no argument and returns success.

use std::process::ExitCode;

/// Runs the program, and returns success.
fn main() -> ExitCode {
    ExitCode::SUCCESS
}
