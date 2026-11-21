// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recorded case of `UPSTREAM-001`: read from its text, and run on the
//! fake machine that answers as the real one did.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, heads, run};

/// The start of each command line by which this stage, and no other, starts
/// ast-grep: its own configuration, in its own folder of copies.
pub(super) const SCANS: &str = "ast-grep scan --config /r/target/xtask/upstream/";

/// A recorded case: the fake machine that answers as the real one did, the
/// arguments the run had, and what it printed.
pub(crate) struct Recorded {
    pub(crate) fake: Fake,
    pub(crate) args: String,
    pub(crate) printed: Vec<String>,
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
    };
    let (_, sections) = case.split_once("=== ").unwrap_or_default();
    for section in sections.split("\n=== ") {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if let Some(header) = title.strip_prefix("case ") {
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

/// Runs a recorded case and holds it to what the real run printed, with the
/// exit that earns; returns the start of each line.
pub(super) fn replayed(case: &str) -> Vec<String> {
    let recorded = recorded(case);

    let run = run(&recorded.args, &recorded.fake);

    assert_eq!(run.out, recorded.printed);
    let exit = if recorded.printed.is_empty() {
        Exit::Clean
    } else {
        Exit::Findings
    };
    assert_eq!(run.exit, exit);
    assert!(recorded.fake.ran(SCANS), "the stage read the copies");
    heads(&run.out)
}
