// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a tool that failed is named: `cargo` when the program itself is not
//! found, the cargo command that cargo lacks, and a tool that ended without
//! a finding, each with the fix that its line carries.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, run, tool_lines};

/// A missing cargo is named as `cargo`, with the toolchain's fix.
///
/// Scenario: `verify --tests` runs on a machine where `cargo`, the program that starts nextest, is not found.
///
/// Expected behavior:
/// - it exits 2;
/// - the one line of a failed tool is exactly the one below: it names `cargo`, and not `cargo-nextest`, and its fix is to install the Rust toolchain with `rustup`.
#[test]
fn a_missing_cargo_is_named_as_cargo_with_the_toolchain_s_fix() {
    let fake = Fake::clean().answering("nextest run", Answer::Missing);

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `cargo` failed: The program `cargo` was not found on `PATH`. — fix: Install the Rust toolchain with `rustup`, and put `cargo` on `PATH`."
        ]
    );
}

/// A cargo command that cargo lacks is a tool that is not installed.
///
/// Scenario: `verify` runs on a machine where cargo exits 101 for `cargo nextest run` and says `` error: no such command: `nextest` `` on standard error.
///
/// Expected behavior:
/// - it exits 2;
/// - the one line of a failed tool is exactly the one below: it names `cargo-nextest` as not installed, and its fix is the command that installs it at its pin, 0.9.152.
#[test]
fn a_cargo_command_that_cargo_lacks_is_a_tool_not_installed() {
    let broken = Answer::Exits(
        101,
        String::new(),
        "error: no such command: `nextest`\n\nhelp: find a package\n".to_owned(),
    );
    let fake = Fake::clean().answering("nextest run", broken);

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `cargo-nextest` failed: `cargo nextest run` is not a command that cargo has, so `cargo-nextest` is not installed. — fix: Install it with `cargo install --locked cargo-nextest --version 0.9.152`."
        ]
    );
}

/// A tool that crashes without a finding exits 2, with its last error.
///
/// Scenario: `verify --fast` runs on a machine where `reuse lint` exits 2, prints nothing on standard output, and two lines on standard error, the last of them an `error:`.
///
/// Expected behavior:
/// - it exits 2;
/// - the one line of a failed tool is exactly the one below: it names `reuse`, the code 2 and the tool's last error, and its fix is the tool's whole command line, to run alone.
#[test]
fn a_tool_that_crashes_without_a_finding_exits_two_with_its_last_error() {
    let broken = Answer::Exits(
        2,
        String::new(),
        "Using CPython\nerror: No interpreter found for Python >=3.15\n".to_owned(),
    );
    let fake = Fake::clean().answering("reuse lint", broken);

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `reuse` failed: `uvx` ended with code 2 and reported no finding. It printed: error: No interpreter found for Python >=3.15. — fix: Run `uvx --from reuse[charset-normalizer]==6.3.0 reuse lint --lines` alone to read the whole of its output, and correct what stops it."
        ]
    );
}
