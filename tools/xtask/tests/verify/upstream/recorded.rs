// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recorded case of `UPSTREAM-001`: read from its text, and run on the
//! fake machine that answers as the real one did.

use crate::fake::{Fake, Run, exits, run};

/// The start of each command line by which this stage, and no other, starts
/// ast-grep: its own configuration, in its own folder of copies.
pub(super) const SCANS: &str = "ast-grep scan --config /r/target/xtask/upstream/";

/// A recorded case: the fake machine that answers as the real one did, the
/// arguments the run had, what it printed, and the exit that its header
/// states.
pub(crate) struct Recorded {
    pub(crate) fake: Fake,
    pub(crate) args: String,
    pub(crate) printed: Vec<String>,
    pub(crate) exit: u8,
}

/// Reads a recorded case. A case is a licence line, a comment that says what
/// it is, then sections, each `=== <title>`, a newline, its body exactly as
/// the run met it, and a newline; `=== end` closes it. The title
/// `$ <command line>` holds what a program answered, its exit on the body's
/// first line, with each NUL written `\0` and each newline of the command
/// line `\n`; a title that is a path is a file the run read, or one that the
/// copy held.
pub(crate) fn recorded(case: &str) -> Recorded {
    let mut found = Recorded {
        fake: Fake::clean(),
        args: String::new(),
        printed: Vec::new(),
        exit: u8::MAX,
    };
    let (_, sections) = case.split_once("=== ").unwrap_or_default();
    for section in sections.split("\n=== ") {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if let Some(header) = title.strip_prefix("case ") {
            found.exit = stated_exit(header);
            header
                .split('`')
                .nth(1)
                .and_then(|line| line.strip_prefix("cargo xtask "))
                .unwrap_or_default()
                .clone_into(&mut found.args);
        } else if title == "verify" {
            found.printed = body.lines().map(str::to_owned).collect();
        } else if let Some(command) = title.strip_prefix("$ ") {
            let (code, stdout) = body.split_once('\n').unwrap_or((body, ""));
            let code = code
                .strip_prefix("exit ")
                .and_then(|code| code.parse().ok());
            found.fake = found.fake.answering(
                &command.replace("\\n", "\n"),
                exits(code.unwrap_or(0), &stdout.replace("\\0", "\0")),
            );
        } else if title != "end" {
            found.fake = found.fake.with_file(title, body);
        }
    }
    found
}

/// Runs a recorded case as the recorded run ran; returns the run, what the
/// real run printed, the exit that the case states, and the machine that it
/// ran on.
pub(super) fn replayed(case: &str) -> (Run, Vec<String>, u8, Fake) {
    let recorded = recorded(case);

    let run = run(&recorded.args, &recorded.fake);

    (run, recorded.printed, recorded.exit, recorded.fake)
}

/// The exit that a case's header says the real run had: the number after
/// its last `exited `, or one that no program gives where it states none,
/// so that its replay fails.
fn stated_exit(header: &str) -> u8 {
    header
        .rsplit_once("exited ")
        .and_then(|(_, code)| code.trim().parse().ok())
        .unwrap_or(u8::MAX)
}
