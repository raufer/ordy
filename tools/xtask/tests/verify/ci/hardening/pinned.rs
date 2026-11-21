// SPDX-License-Identifier: MIT OR Apache-2.0
//! The workflows' lint and the secret scanner, held to their pins by
//! `cargo xtask doctor` on the fake machine, whose manifest pins the lint on
//! line 11 and the scanner on line 12.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, exits, run, tool_lines};

/// `doctor` holds the workflows' lint and the secret scanner to their pins.
///
/// Scenario: `doctor` runs on a machine where, in turn, `zizmor --version`
/// reports 1.31.0 and `gitleaks --version` reports 8.30.0, each in the words
/// that the program prints its version in; the pins are 1.32.0 and 8.30.1.
///
/// Expected behavior:
/// - each exits with findings;
/// - each gives exactly the one finding beside it: `PIN-001` at the pin's
///   own line, with both versions, how to have the program at its pin, and
///   the other way, moving the pin.
#[test]
fn doctor_holds_the_lint_and_the_scanner_to_their_pins() {
    for (asked, printed, finding) in [
        (
            "zizmor --version",
            "zizmor 1.31.0\n",
            "[PIN-001] tools/xtask/Cargo.toml:11: `zizmor --version` reports 1.31.0, and the pin is 1.32.0. — fix: Install it with `cargo install --locked zizmor --version 1.32.0`. Or set the pin to 1.31.0 in the change that moves the tool to it.",
        ),
        (
            "gitleaks --version",
            "gitleaks version 8.30.0\n",
            "[PIN-001] tools/xtask/Cargo.toml:12: `gitleaks --version` reports 8.30.0, and the pin is 8.30.1. — fix: Install `gitleaks` 8.30.1 from its release's archive, and put it on `PATH`. Or set the pin to 8.30.0 in the change that moves the tool to it.",
        ),
    ] {
        let fake = Fake::clean().answering(asked, exits(0, printed));

        let run = run("doctor", &fake);

        assert_eq!(run.exit, Exit::Findings, "{asked}");
        assert_eq!(run.out, [finding], "{asked}");
    }
}

/// A lint or a scanner that is not on the path is a failed tool of
/// `doctor`, with how to have it.
///
/// Scenario: `doctor` runs on a machine where, in turn, the program
/// `zizmor` and the program `gitleaks` are not found.
///
/// Expected behavior:
/// - each exits as a failed tool, with no finding;
/// - standard error holds exactly the one line beside each: the program
///   that was not found, and how to have it at its pin.
#[test]
fn a_lint_or_a_scanner_that_is_not_on_the_path_is_a_failed_tool_of_doctor() {
    for (asked, failed) in [
        (
            "zizmor --version",
            "tool `zizmor` failed: The program `zizmor` was not found on `PATH`. — fix: Install it with `cargo install --locked zizmor --version 1.32.0`.",
        ),
        (
            "gitleaks --version",
            "tool `gitleaks` failed: The program `gitleaks` was not found on `PATH`. — fix: Install `gitleaks` 8.30.1 from its release's archive, and put it on `PATH`.",
        ),
    ] {
        let fake = Fake::clean().answering(asked, Answer::Missing);

        let run = run("doctor", &fake);

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{asked}"
        );
        assert_eq!(tool_lines(&run.err), [failed], "{asked}");
    }
}

/// The committed manifest holds a row for the lint and for the scanner, each
/// of its pin's version, from its release's own address.
///
/// Scenario: the tool's manifest, as committed, is read for the two pins and
/// the two rows of the archives.
///
/// Expected behavior:
/// - the pins are `zizmor = "1.32.0"` and `gitleaks = "8.30.1"`;
/// - each row's address is the release of that version, for Linux on
///   x86-64, and its kind is `tar.gz`;
/// - each row's digest is the one written below, which is the digest that
///   the release itself states for that archive.
#[test]
fn the_committed_manifest_holds_a_row_for_the_lint_and_for_the_scanner() {
    let manifest = include_str!("../../../../Cargo.toml");
    for line in [
        "zizmor = \"1.32.0\"",
        "gitleaks = \"8.30.1\"",
        "[package.metadata.archives.zizmor]\nversion = \"1.32.0\"\naddress = \"https://github.com/zizmorcore/zizmor/releases/download/v1.32.0/zizmor-x86_64-unknown-linux-gnu.tar.gz\"\nsha256 = \"bb110cc765eca9cd7efb2e284a956be5974c60027b0970f16397d86208a9957b\"\nkind = \"tar.gz\"\nprograms = [\"zizmor\"]\n",
        "[package.metadata.archives.gitleaks]\nversion = \"8.30.1\"\naddress = \"https://github.com/gitleaks/gitleaks/releases/download/v8.30.1/gitleaks_8.30.1_linux_x64.tar.gz\"\nsha256 = \"551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb\"\nkind = \"tar.gz\"\nprograms = [\"gitleaks\"]\n",
    ] {
        assert_eq!(manifest.matches(line).count(), 1, "{line}");
    }
}
