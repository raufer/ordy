// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command lines of `verdict` that the tool refuses, through `cargo
//! xtask verdict` on the fake machine.

use xtask::finding::Exit;

use super::ask;
use super::verdict::listed;
use crate::fake::Fake;

/// A command line of `verdict` that cannot be read is refused.
///
/// Scenario: `verdict` with no `--due`, with no `--jobs`, with an argument
/// it does not take, with one that `plan` takes, with `--due` given twice,
/// and with `--jobs` given no value; the list holds `plan`, which succeeded.
///
/// Expected behavior:
/// - each ends as a failed tool, and prints nothing on standard output.
#[test]
fn a_command_line_of_verdict_that_cannot_be_read_is_refused() {
    for args in [
        &["verdict", "--jobs", "jobs.json"][..],
        &["verdict", "--due", "plan"],
        &[
            "verdict",
            "--due",
            "plan",
            "--jobs",
            "jobs.json",
            "--all",
            "x",
        ],
        &[
            "verdict",
            "--due",
            "plan",
            "--jobs",
            "jobs.json",
            "--stage",
            "pr",
        ],
        &[
            "verdict",
            "--due",
            "plan",
            "--due",
            "verify",
            "--jobs",
            "jobs.json",
        ],
        &["verdict", "--due", "plan", "--jobs"],
    ] {
        let fake = Fake::clean().with_file("jobs.json", &listed(&[("plan", "success")]));

        let run = ask(args, &fake);

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{args:?}"
        );
    }
}
