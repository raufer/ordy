// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recorded case of the lints on the hubs: read from its text, and run on
//! the fake machine that answers as the real one did.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, heads, run};

/// Returns the fake machine of a recorded case, and what `verify --fast`
/// printed in it. A case is a comment that says what it is, then sections,
/// each `=== <title>` and its body: what `cargo metadata` printed, what
/// `verify --fast` printed, what git printed for a command line that holds
/// `<key>` under `$ <key>: exit <code>`, a `\0` written for each byte zero
/// of a list that git ends with one, each file under its path, and
/// `symbolic link <path>` for a file that is one.
fn recorded(case: &str) -> (Fake, Vec<String>) {
    let mut fake = Fake::clean();
    let mut printed = Vec::new();
    for section in case.split("=== ").skip(1) {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        let git = title
            .strip_prefix("$ ")
            .and_then(|rest| rest.split_once(": exit "));
        if title == "cargo metadata --format-version 1 --no-deps" {
            fake = fake.answering("cargo metadata", exits(0, body));
        } else if title == "verify --fast" {
            printed = body.lines().map(str::to_owned).collect();
        } else if let Some(link) = title.strip_prefix("symbolic link ") {
            fake = fake.linking(&format!("/r/{link}"));
        } else if let Some((key, code)) = git {
            let said = if body.contains("\\0") {
                body.trim_end_matches('\n').replace("\\0", "\0")
            } else {
                body.to_owned()
            };
            fake = fake.answering(key, exits(code.parse().unwrap_or(1), &said));
        } else {
            fake = fake.with_file(&format!("/r/{title}"), body);
        }
    }
    (fake, printed)
}

/// Runs `verify --fast` on a recorded case, and holds that it printed what
/// the real run printed, with the exit that earns; returns the start of each
/// line, and the lines.
pub(super) fn replayed(case: &str) -> (Vec<String>, Vec<String>) {
    let (fake, printed) = recorded(case);

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, printed);
    let exit = if printed.is_empty() {
        Exit::Clean
    } else {
        Exit::Findings
    };
    assert_eq!(run.exit, exit);
    (heads(&run.out), run.out)
}

/// What the line that starts with `head` says, between its place and its fix.
pub(super) fn said(lines: &[String], head: &str) -> String {
    lines
        .iter()
        .find_map(|line| line.strip_prefix(head))
        .and_then(|rest| rest.strip_prefix(": "))
        .and_then(|rest| rest.split(" — fix: ").next())
        .unwrap_or_default()
        .to_owned()
}
