// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recorded case of the Python member: read from its text, and replayed on
//! the fake machine that answers each command as the real one did.

use super::HUBS;
use crate::fake::{Answer, Fake, PYTEST_REPORT, heads, run, tool_lines};

/// One recorded case, ready to replay.
pub(crate) struct Case {
    /// The machine that answers as the real one did.
    pub(crate) fake: Fake,
    /// What the real run of `verify` printed on standard output.
    pub(crate) printed: Vec<String>,
    /// How the real run ended.
    pub(crate) exit: u8,
    /// Each tool's command, as the real run's stage started it.
    pub(crate) commands: Vec<String>,
    /// Each failed tool's line, as the real run printed it on standard error.
    pub(crate) failed: Vec<String>,
}

/// Reads a case: the machine in git with the case's change, each command
/// answered as recorded, the report and the files where the stages read
/// them. A title that does not read as its kind is kept as it is, with an
/// exit that no program gives, so that its replay fails.
pub(crate) fn planted(case: &str) -> Case {
    let mut fake = Fake::clean();
    let (mut tracked, mut untracked) = (String::new(), String::new());
    let (mut printed, mut exit, mut failed) = (Vec::new(), 0, Vec::new());
    let mut answers: Vec<(String, i32, String, String)> = Vec::new();
    for section in case.split("\n=== ").skip(1) {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if title == "changed" {
            tracked = body.trim_end().replace("\\0", "\0");
        } else if title == "untracked" {
            untracked = body.trim_end().replace("\\0", "\0");
        } else if let Some(code) = title.strip_prefix("verify: exit ") {
            printed = body.lines().map(str::to_owned).collect();
            exit = code.parse().unwrap_or(u8::MAX);
        } else if title == "failed" {
            failed = body.lines().map(str::to_owned).collect();
        } else if title == "stderr" {
            if let Some(last) = answers.last_mut() {
                body.clone_into(&mut last.3);
            }
        } else if title == "report" {
            fake = fake.with_file(PYTEST_REPORT.0, body);
        } else if let Some(path) = title.strip_prefix("file ") {
            fake = fake.with_file(&format!("/r/{path}"), body);
        } else {
            let (command, code) = title.rsplit_once(": exit ").unwrap_or((title, ""));
            let code = code.parse().unwrap_or(i32::MIN);
            answers.push((command.to_owned(), code, body.to_owned(), String::new()));
        }
    }
    let mut commands = Vec::new();
    for (command, code, stdout, stderr) in answers {
        fake = fake.answering(&command, Answer::Exits(code, stdout, stderr));
        commands.push(command);
    }
    Case {
        fake: fake.holding(HUBS).in_git(&tracked, &untracked),
        printed,
        exit,
        commands,
        failed,
    }
}

/// Replays a case, holds what `verify` prints, each tool it says failed and
/// how it ends to the real run's, and each command to the one recorded; returns the heads of the
/// findings and the notes.
pub(crate) fn replayed(case: &Case) -> (Vec<String>, Vec<String>) {
    let run = run("verify", &case.fake);

    assert_eq!(run.out, case.printed);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(run.exit.code(), case.exit);
    for command in &case.commands {
        assert_eq!(
            case.fake.lines(command),
            std::slice::from_ref(command),
            "{command}"
        );
    }
    (heads(&run.out), run.err)
}
