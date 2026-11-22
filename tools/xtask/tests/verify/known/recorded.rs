// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recorded case of the known findings: read from its text, and run on
//! the fake machine that answers as the real one did.

use xtask::finding::Exit;

use super::stand_in::{self, Asked};
use crate::fake::{Fake, Run, exits, run};

/// A recorded case: the fake machine that answers as the real one did, the
/// arguments the run had, what it printed, the exit that its header states,
/// and whether it ran the stand-in's stages.
pub(crate) struct Recorded {
    pub(crate) fake: Fake,
    args: String,
    pub(crate) printed: Vec<String>,
    pub(crate) exit: u8,
    stand_in: bool,
}

impl Recorded {
    /// Runs the case on its fake machine, as the recorded run ran.
    pub(crate) fn run(&self) -> Run {
        if self.stand_in {
            stand_in_run(&self.fake, Asked::Changed)
        } else {
            run(&self.args, &self.fake)
        }
    }
}

/// Runs the stand-in's stages on `fake`, as `verify --fast` runs its own,
/// with `--all` when asked.
pub(super) fn stand_in_run(fake: &Fake, asked: Asked) -> Run {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = stand_in::verify(fake, asked, &mut out, &mut err);
    let lines = |bytes: Vec<u8>| {
        String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::to_owned)
            .collect()
    };
    Run {
        exit: exit.unwrap_or(Exit::ToolFailed),
        out: lines(out),
        err: lines(err),
    }
}

/// Reads a recorded case. A case is sections, each `=== <title>`, a newline,
/// its body exactly as the run met it, and a newline; `=== end` closes it.
/// The title `$ <command line>` holds what a program answered, its exit on
/// the body's first line, with each NUL written `\0`; any other path is a
/// file the run read. What stands before the first section is the case
/// file's own licence line. The hubs of the workspace that every case
/// describes are those of `cases/known/hubs.txt`.
pub(crate) fn recorded(case: &str) -> Recorded {
    let mut found = Recorded {
        fake: Fake::clean().holding(include_str!("../cases/known/hubs.txt")),
        args: String::new(),
        printed: Vec::new(),
        exit: u8::MAX,
        stand_in: false,
    };
    let (_, sections) = case.split_once("=== ").unwrap_or_default();
    for section in sections.split("\n=== ") {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if let Some(header) = title.strip_prefix("case ") {
            found.stand_in = header.contains("the stand-in's stages");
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
/// real run printed, and the exit that the case states.
pub(crate) fn replayed(case: &str) -> (Run, Vec<String>, u8) {
    let recorded = recorded(case);

    let run = recorded.run();

    (run, recorded.printed, recorded.exit)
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
