// SPDX-License-Identifier: MIT OR Apache-2.0
//! The release entry that the job `publish` attaches as JSON. Its step
//! reads the committed `releases/<version>.toml` with Python's own reader
//! of TOML, so that no program that the run built runs in that job, and
//! writes the one line that `cargo xtask release` prints of the same entry.
//! This file runs that step's Python, as the committed workflow holds it,
//! over entries that the command writes, and holds what it prints to the
//! command's line, byte for byte.

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use xtask::changelog::release::entry::{self, Change, Entry};
use xtask::changelog::release::version::Version;

use super::whole::script_of_publish;

/// The step of the job `publish` that writes the entry as JSON.
const STEP: &str = "Write the release entry as JSON, and sum what the release attaches";

/// Returns the Python that the step runs: the lines between its `<<'EOF'`
/// and its `EOF`, each as the shell hands it to Python.
fn python() -> String {
    let script = script_of_publish(STEP);
    let mut lines = script
        .lines()
        .skip_while(|line| !line.ends_with("<<'EOF'"))
        .skip(1)
        .take_while(|line| *line != "EOF")
        .collect::<Vec<_>>()
        .join("\n");
    lines.push('\n');
    lines
}

/// Returns what the step's Python prints of the entry whose file holds
/// `text`, written in the folder `folder`, with how Python ended.
fn printed(folder: &Path, text: &str) -> (bool, String) {
    let file = folder.join("entry.toml");
    let Ok(()) = fs::write(&file, text) else {
        return (false, format!("{} could not be written", file.display()));
    };
    let Ok(mut running) = Command::new("python3")
        .arg("-I")
        .arg("-")
        .arg(&file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    else {
        return (false, "python3 did not start".to_owned());
    };
    if let Some(mut input) = running.stdin.take() {
        let _ = input.write_all(python().as_bytes());
    }
    running.wait_with_output().map_or_else(
        |_| (false, "python3 did not end".to_owned()),
        |output| {
            (
                output.status.success(),
                String::from_utf8_lossy(if output.status.success() {
                    &output.stdout
                } else {
                    &output.stderr
                })
                .into_owned(),
            )
        },
    )
}

/// Returns the alpha `0.1.0-alpha.1` of 10 December 2026, with `changes`.
fn alpha(changes: Vec<Change>) -> Entry {
    Entry {
        version: Version {
            major: 0,
            minor: 1,
            patch: 0,
            alpha: Some(1),
        },
        day: "2026-12-10".to_owned(),
        changes,
    }
}

/// Returns a change named `name`, of the kind `kind`, that does not break,
/// on `surfaces`, saying `text`.
fn change(name: &str, kind: &str, surfaces: &[&str], text: &str) -> Change {
    Change {
        name: name.to_owned(),
        kind: kind.to_owned(),
        breaks: false,
        surfaces: surfaces
            .iter()
            .map(|surface| (*surface).to_owned())
            .collect(),
        text: text.to_owned(),
    }
}

/// The line that the job attaches is the line that the command prints of
/// the same entry, byte for byte, whatever the entry holds.
///
/// Scenario: the step's Python, as the committed workflow holds it, reads
/// in turn the files that the command writes of three entries of
/// `0.1.0-alpha.1`: one with two changes, the first of which breaks on two
/// surfaces; one with no change; and one whose change's text holds a quote,
/// a backslash, a tab, a line feed, the two characters that end a line for
/// some readers, U+2028 and U+2029, a letter and an arrow beyond ASCII, and
/// a crab beyond the first plane.
///
/// Expected behavior:
/// - the step holds Python between its `<<'EOF'` and its `EOF`;
/// - for each entry Python ends well, and prints exactly the line that
///   `entry::json` gives of it: the same keys in the same order, compact,
///   each character kept as the command keeps it, with no line feed.
#[test]
fn the_entry_that_the_release_attaches_is_the_line_that_the_command_prints() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("release-attached");
    let _ = fs::remove_dir_all(&folder);
    assert!(fs::create_dir_all(&folder).is_ok());
    let mut breaking = change(
        "check-command",
        "added",
        &["ordy check", "check.v0"],
        "`ordy check` checks a change.",
    );
    breaking.breaks = true;
    let entries = [
        alpha(vec![
            breaking,
            change(
                "why-format",
                "changed",
                &["chain.v0"],
                "The chain is shorter.",
            ),
        ]),
        alpha(Vec::new()),
        alpha(vec![change(
            "odd-text",
            "fixed",
            &["ordy why"],
            "A \"quote\", a back\\slash,\ta tab,\na line feed, \u{2028}, \u{2029}, é → 🦀.",
        )]),
    ];

    assert!(python().starts_with("import json\n"));
    for entry in &entries {
        assert_eq!(
            printed(&folder, &entry::written(entry)),
            (true, entry::json(entry))
        );
    }
}
