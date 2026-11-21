// SPDX-License-Identifier: MIT OR Apache-2.0
//! perch's pin, as `cargo xtask doctor` holds it: by reading the pin and
//! the three files beside it, and by asking Node its version. It fetches
//! nothing, and starts nothing of perch.

use std::path::Path;

use xtask::finding::Exit;
use xtask::semantic::package::{File, Files, agree};

use crate::fake::perch::PERCH;
use crate::fake::{Answer, Fake, exits, metadata, run, tool_lines};

/// The fix of a pin whose parts do not agree.
const MEND: &str = "— fix: Set the pin and `@lakeday/perch` in `package.json` to one version, write the lock again with `npm install --package-lock-only --ignore-scripts` in the folder of `package.json`, and set `parsers.json` to the version and the digests of the release of the parser pack that the lock holds.";

/// On the clean machine `doctor` reads the pin's files, asks Node its
/// version, and starts nothing else for perch.
///
/// Scenario: the clean machine holds the pin's three files as the tree
/// has them, its pin of perch is 0.5.2, and Node reports 22.23.5.
///
/// Expected behavior:
/// - the exit is 0, and nothing is printed;
/// - `node --version` is started once;
/// - no command of `npm` and none of `npx` is started.
#[test]
fn on_the_clean_machine_doctor_reads_the_pin_s_files_and_asks_node_alone() {
    let fake = Fake::clean();

    let run = run("doctor", &fake);

    assert_eq!((run.exit, run.out.len()), (Exit::Clean, 0));
    assert_eq!(fake.lines("node "), ["node --version"]);
    assert_eq!(fake.lines("npm"), Vec::<String>::new());
    assert_eq!(fake.lines("npx"), Vec::<String>::new());
}

/// The tree's own pin agrees with its three files.
///
/// Scenario: the pin of perch is read from this crate's manifest, as
/// committed, and is held to the three files of `perch/`, as committed.
///
/// Expected behavior:
/// - the manifest states a pin of perch;
/// - nothing is found.
#[test]
fn the_tree_s_own_pin_agrees_with_its_three_files() {
    let manifest = include_str!("../../../Cargo.toml");
    let pin = manifest
        .lines()
        .find_map(|line| line.strip_prefix("perch = \"")?.strip_suffix('"'));
    let file = |at: usize| File {
        path: PERCH[at].0.trim_start_matches("/r/").to_owned(),
        text: PERCH[at].1.to_owned(),
    };
    let files = Files {
        package: file(0),
        lock: file(1),
        parsers: file(2),
    };

    assert!(pin.is_some());
    let found: Vec<String> = agree(pin.unwrap_or_default(), &files)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(found, Vec::<String>::new());
}

/// A pin that moved without its files is `PIN-001`, at each file that
/// names the other version.
///
/// Scenario: the pin of perch is 0.5.0, and the files are the tree's,
/// which name perch at 0.5.2 on line 6 of `package.json` and on line 12 of
/// the lock.
///
/// Expected behavior:
/// - the two findings are exactly the lines below, each with the fix that
///   names the three things to bring to one version;
/// - the exit is 1.
#[test]
fn a_pin_that_moved_without_its_files_is_pin_001_at_each_file() {
    let moved = metadata("0.13.6").replace("\"perch\":\"0.5.2\"", "\"perch\":\"0.5.0\"");
    assert_ne!(moved, metadata("0.13.6"));
    let fake = Fake::clean().answering("cargo metadata", exits(0, &moved));

    let run = run("doctor", &fake);

    assert_eq!(
        run.out,
        [
            format!(
                "[PIN-001] tools/xtask/perch/package-lock.json:12: The lock holds `@lakeday/perch` at 0.5.2, and the pin is 0.5.0. {MEND}"
            ),
            format!(
                "[PIN-001] tools/xtask/perch/package.json:6: The file names `@lakeday/perch` at 0.5.2, and the pin is 0.5.0. {MEND}"
            ),
        ]
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// A manifest with no pin of perch is `PIN-001`, at the table of the pins.
///
/// Scenario: cargo's description of the workspace holds no pin of perch;
/// the table of the pins opens on line 4 of the manifest.
///
/// Expected behavior:
/// - the one finding is exactly the line below;
/// - the exit is 1;
/// - Node is not asked its version.
#[test]
fn a_manifest_with_no_pin_of_perch_is_pin_001_at_the_table_of_the_pins() {
    let unpinned = metadata("0.13.6").replace(",\"perch\":\"0.5.2\"", "");
    assert_ne!(unpinned, metadata("0.13.6"));
    let fake = Fake::clean().answering("cargo metadata", exits(0, &unpinned));

    let run = run("doctor", &fake);

    assert_eq!(
        run.out,
        [
            "[PIN-001] tools/xtask/Cargo.toml:4: The tool `perch` has no pin. — fix: Add `perch = \"<version>\"` under `[package.metadata.pins]` in `tools/xtask/Cargo.toml`, with the version that `perch/package.json` names."
        ]
    );
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(fake.lines("node "), Vec::<String>::new());
}

/// A file of the pin that is not there is a failed tool.
///
/// Scenario: the machine holds no `package-lock.json` in the folder of
/// the pin.
///
/// Expected behavior:
/// - the exit is 2, and nothing is printed on standard output;
/// - the one failed tool is `xtask`, and its line is exactly the one below.
#[test]
fn a_file_of_the_pin_that_is_not_there_is_a_failed_tool() {
    let mut fake = Fake::clean();
    fake.files.retain(|(path, _)| path != Path::new(PERCH[1].0));

    let run = run("doctor", &fake);

    assert_eq!((run.exit, run.out.len()), (Exit::ToolFailed, 0));
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: `tools/xtask/perch/package-lock.json`, a file of the pin of `perch`, cannot be read: No such file or directory. — fix: Restore the file as the repository holds it."
        ]
    );
}

/// The Node in use is held to the oldest that the lock says perch runs on.
///
/// Scenario: the members are four versions that `node --version` reports,
/// where the lock's entry of perch, on line 12, says Node 22 or a later
/// one: 22.0.0, the oldest; 26.11.1, a later one; 21.9.0, just under; and
/// 20.19.0.
///
/// Expected behavior:
/// - 22.0.0 and 26.11.1 give no finding, and exit 0;
/// - 21.9.0 and 20.19.0 each give one `PIN-001` at line 12 of the lock,
///   exactly the line below, and exit 1.
#[test]
fn the_node_in_use_is_held_to_the_oldest_that_the_lock_says_perch_runs_on() {
    for (reported, old) in [
        ("22.0.0", false),
        ("26.11.1", false),
        ("21.9.0", true),
        ("20.19.0", true),
    ] {
        let fake = Fake::clean().answering("node --version", exits(0, &format!("v{reported}\n")));

        let run = run("doctor", &fake);

        let printed = if old {
            vec![format!(
                "[PIN-001] tools/xtask/perch/package-lock.json:12: `node --version` reports {reported}, and the lock says that `perch` runs on Node 22 or a later one. — fix: Install Node 22 or a later one, and put `node` and `npm` on `PATH`."
            )]
        } else {
            Vec::new()
        };
        assert_eq!(run.out, printed, "{reported}");
        assert_eq!(run.exit == Exit::Findings, old, "{reported}");
    }
}

/// A range of Node that `doctor` does not read is `PIN-001`, and Node is
/// not asked.
///
/// Scenario: the lock's entry of perch says that it runs on Node `^22`, a
/// range of another form than `>=22`.
///
/// Expected behavior:
/// - the one finding, at line 12 of the lock, says that the range is not
///   read and that the Node in use is held to nothing;
/// - the exit is 1;
/// - `node --version` is not started.
#[test]
fn a_range_of_node_that_doctor_does_not_read_is_pin_001() {
    let lock = PERCH[1]
        .1
        .replacen("\"node\": \">=22\"", "\"node\": \"^22\"", 1);
    assert_ne!(lock, PERCH[1].1);
    let fake = Fake::clean().with_file(PERCH[1].0, &lock);

    let run = run("doctor", &fake);

    assert_eq!(
        run.out,
        [format!(
            "[PIN-001] tools/xtask/perch/package-lock.json:12: The lock says that `perch` runs on Node `^22`, a range that `doctor` does not read, so the Node in use is held to nothing. {MEND}"
        )]
    );
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(fake.lines("node "), Vec::<String>::new());
}

/// A machine with no Node has failed, and no finding is made of it.
///
/// Scenario: the program `node` is not on `PATH`.
///
/// Expected behavior:
/// - the exit is 2, and nothing is printed on standard output;
/// - the one failed tool is `node`, and its line is exactly the one below.
#[test]
fn a_machine_with_no_node_has_failed() {
    let fake = Fake::clean().answering("node --version", Answer::Missing);

    let run = run("doctor", &fake);

    assert_eq!((run.exit, run.out.len()), (Exit::ToolFailed, 0));
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `node` failed: The program `node` was not found on `PATH`. — fix: Install Node 22 or a later one, and put `node` and `npm` on `PATH`."
        ]
    );
}
