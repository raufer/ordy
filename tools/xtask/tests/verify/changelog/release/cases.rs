// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of the release, replayed.

use std::path::Path;

use xtask::finding::Exit;
use xtask::system::System as _;

use super::{Released, left, released};
use crate::changelog::replayed;
use crate::fake::{Run, heads, run};

/// Runs the recorded case and returns the run with the case.
fn replay(case: &str) -> (Run, Released) {
    let released = released(case);
    let run = run(&released.recorded.args, &released.recorded.fake);
    (run, released)
}

/// Holds that the machine was asked to write and to remove exactly what the real run of `released` wrote and removed, each file with the text recorded.
fn assert_did_what_the_real_run_did(released: &Released, candidates: &[&str]) {
    for (path, text) in &released.wrote {
        assert_eq!(
            released.recorded.fake.written(path).as_ref(),
            Some(text),
            "{path}"
        );
    }
    for path in &released.removed {
        assert!(released.recorded.fake.removed(path), "{path}");
    }
    for path in candidates {
        let recorded = released.wrote.iter().any(|(wrote, _)| wrote == path);
        assert_eq!(
            released.recorded.fake.written(path).is_some(),
            recorded,
            "{path}"
        );
    }
}

/// Returns the lines of `text` that open with `start`.
fn opening<'t>(text: &'t str, start: &str) -> Vec<&'t str> {
    text.lines()
        .filter(|line| line.starts_with(start))
        .collect()
}

/// A first release gathers the five waiting files into the entry of the version that the manifest states.
///
/// Scenario: on a copy of this tree, five files wait under `changes/`, each of the kind `added`, no entry exists, and the root's manifest states `0.1.0`; `release --day 2026-11-21` runs.
///
/// Expected behavior:
/// - it exits clean and prints the one line that the real run printed: the entry of `0.1.0` of that day as JSON, with the five changes in the order of their names;
/// - it writes the entry `releases/0.1.0.toml` and `CHANGELOG.md`, each with the text that the real run wrote, and no manifest;
/// - the page has the one heading `## 0.1.0 - 2026-11-21`, the one kind `### Added` and five changes;
/// - it removes the five files, and its note says what it did.
#[test]
fn a_first_release_gathers_the_five_waiting_files() {
    let (run, released) = replay(include_str!("../../cases/changelog/release-first.txt"));

    assert_eq!(
        (run.exit, &run.out),
        (Exit::Clean, &released.recorded.printed)
    );
    let line: serde_json::Value = serde_json::from_str(&run.out[0]).unwrap();
    let names: Vec<&str> = line["changes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|change| change["name"].as_str())
        .collect();
    assert_eq!(line["format_version"], 1);
    assert_eq!(line["version"], "0.1.0");
    assert_eq!(line["day"], "2026-11-21");
    assert_eq!(
        names,
        [
            "describe-command",
            "description-shape",
            "output-line",
            "registry-data",
            "version-option"
        ]
    );
    assert_did_what_the_real_run_did(
        &released,
        &["/r/releases/0.1.0.toml", "/r/CHANGELOG.md", "/r/Cargo.toml"],
    );
    let paths: Vec<&str> = released
        .wrote
        .iter()
        .map(|(path, _)| path.as_str())
        .collect();
    assert_eq!(paths, ["/r/releases/0.1.0.toml", "/r/CHANGELOG.md"]);
    let page = released.recorded.fake.written("/r/CHANGELOG.md").unwrap();
    assert_eq!(opening(&page, "## "), ["## 0.1.0 - 2026-11-21"]);
    assert_eq!(opening(&page, "### "), ["### Added"]);
    assert_eq!(opening(&page, "- ").len(), 5);
    assert_eq!(
        released.removed,
        [
            "/r/changes/describe-command.toml",
            "/r/changes/description-shape.toml",
            "/r/changes/output-line.toml",
            "/r/changes/registry-data.toml",
            "/r/changes/version-option.toml"
        ]
    );
    assert_eq!(
        run.err,
        [
            "note: `release` gathered 5 file(s) of `changes/` into `releases/0.1.0.toml` for 2026-11-21, wrote `CHANGELOG.md` and left the program at `0.1.0`, as `Cargo.toml` states it."
        ]
    );
}

/// The command run again on the released tree writes nothing.
///
/// Scenario: the real command was run a second time on the tree that the first release left, where no file waits; the case is replayed. Then the command runs on the machine of the first release as that release left it.
///
/// Expected behavior:
/// - each run exits with findings and prints the one `[release]` finding at `changes`, that no file waits;
/// - neither writes the entry of `0.1.0` or of `0.1.1`, `CHANGELOG.md` or a manifest, and the real run wrote and removed nothing.
#[test]
fn the_command_run_again_on_the_released_tree_writes_nothing() {
    let (again, released) = replay(include_str!("../../cases/changelog/release-again.txt"));
    let after = left(super::released(include_str!(
        "../../cases/changelog/release-first.txt"
    )));

    let second = run("release --day 2026-11-21", &after);

    for run in [&again, &second] {
        assert_eq!(run.exit, Exit::Findings);
        assert_eq!(heads(&run.out), ["[release] changes:1"]);
    }
    assert_eq!(again.out, released.recorded.printed);
    assert_eq!((released.wrote.len(), released.removed.len()), (0, 0));
    for fake in [&released.recorded.fake, &after] {
        for path in [
            "/r/releases/0.1.0.toml",
            "/r/releases/0.1.1.toml",
            "/r/CHANGELOG.md",
            "/r/Cargo.toml",
        ] {
            assert_eq!(fake.written(path), None, "{path}");
        }
    }
}

/// A release after the first, whose files do not break, is the next patch, and raises the program's version.
///
/// Scenario: on the tree that the first release left, one file of the kind `fixed` waits that does not break, and the root's manifest states `0.1.0`; `release --day 2026-11-28` runs.
///
/// Expected behavior:
/// - it exits clean and prints the line that the real run printed, the entry of `0.1.1`;
/// - it writes the entry `releases/0.1.1.toml`, `CHANGELOG.md` and the root's manifest, each with the text that the real run wrote;
/// - the page lists `0.1.1` above `0.1.0`, and the manifest's one changed line states `version = "0.1.1"`;
/// - it removes the one file, and its note says that the program was raised from `0.1.0` to `0.1.1`.
#[test]
fn a_later_release_whose_files_do_not_break_is_the_next_patch() {
    let (run, released) = replay(include_str!("../../cases/changelog/release-patch.txt"));

    assert_eq!(
        (run.exit, &run.out),
        (Exit::Clean, &released.recorded.printed)
    );
    assert_did_what_the_real_run_did(
        &released,
        &["/r/releases/0.1.1.toml", "/r/CHANGELOG.md", "/r/Cargo.toml"],
    );
    let paths: Vec<&str> = released
        .wrote
        .iter()
        .map(|(path, _)| path.as_str())
        .collect();
    assert_eq!(
        paths,
        ["/r/releases/0.1.1.toml", "/r/CHANGELOG.md", "/r/Cargo.toml"]
    );
    let page = released.recorded.fake.written("/r/CHANGELOG.md").unwrap();
    assert_eq!(
        opening(&page, "## "),
        ["## 0.1.1 - 2026-11-28", "## 0.1.0 - 2026-11-21"]
    );
    let before = released
        .recorded
        .fake
        .read(Path::new("/r/Cargo.toml"))
        .unwrap();
    let after = released.recorded.fake.written("/r/Cargo.toml").unwrap();
    let changed: Vec<(&str, &str)> = before
        .lines()
        .zip(after.lines())
        .filter(|(was, is)| was != is)
        .collect();
    assert_eq!(changed, [("version = \"0.1.0\"", "version = \"0.1.1\"")]);
    assert_eq!(released.removed, ["/r/changes/wider-refusal.toml"]);
    assert_eq!(
        run.err,
        [
            "note: `release` gathered 1 file(s) of `changes/` into `releases/0.1.1.toml` for 2026-11-28, wrote `CHANGELOG.md` and raised the program from `0.1.0` to `0.1.1` in `Cargo.toml`."
        ]
    );
}

/// A release after the first, one of whose files breaks, is the next minor.
///
/// Scenario: on the tree that the patch left, two files wait, of which the one of the kind `removed` states `breaks = true`, and the root's manifest states `0.1.1`; `release --day 2026-12-05` runs.
///
/// Expected behavior:
/// - it exits clean and prints the line that the real run printed, the entry of `0.2.0`;
/// - it writes the entry `releases/0.2.0.toml`, `CHANGELOG.md` and the root's manifest, each with the text that the real run wrote;
/// - the page lists `0.2.0` first, and under it `### Changed` and then `### Removed`, whose one change opens with `**Breaks.**`;
/// - it removes the two files.
#[test]
fn a_later_release_one_of_whose_files_breaks_is_the_next_minor() {
    let (run, released) = replay(include_str!("../../cases/changelog/release-minor.txt"));

    assert_eq!(
        (run.exit, &run.out),
        (Exit::Clean, &released.recorded.printed)
    );
    assert_did_what_the_real_run_did(
        &released,
        &["/r/releases/0.2.0.toml", "/r/CHANGELOG.md", "/r/Cargo.toml"],
    );
    let paths: Vec<&str> = released
        .wrote
        .iter()
        .map(|(path, _)| path.as_str())
        .collect();
    assert_eq!(
        paths,
        ["/r/releases/0.2.0.toml", "/r/CHANGELOG.md", "/r/Cargo.toml"]
    );
    let page = released.recorded.fake.written("/r/CHANGELOG.md").unwrap();
    assert_eq!(
        opening(&page, "## "),
        [
            "## 0.2.0 - 2026-12-05",
            "## 0.1.1 - 2026-11-28",
            "## 0.1.0 - 2026-11-21"
        ]
    );
    assert_eq!(opening(&page, "### ")[..2], ["### Changed", "### Removed"]);
    assert_eq!(
        opening(&page, "- **Breaks.**"),
        ["- **Breaks.** The line no longer carries `fix`. [`output.v1`, `importa describe`]"]
    );
    assert_eq!(
        released.removed,
        ["/r/changes/a-note.toml", "/r/changes/drop-the-fix.toml"]
    );
}

/// A release whose number an entry holds is refused, and nothing is written.
///
/// Scenario: on the tree that the minor left, the root's manifest states `0.1.1` again and one file waits that breaks, so that the release would be `0.2.0`, which an entry holds; `release --day 2026-12-12` runs.
///
/// Expected behavior:
/// - it exits with findings and prints the one line that the real run printed: a `[release]` finding at `releases/0.2.0.toml`;
/// - it writes no entry, no page and no manifest, and removes no file, as the real run did not.
#[test]
fn a_release_whose_number_an_entry_holds_is_refused() {
    let (run, released) = replay(include_str!("../../cases/changelog/release-twice.txt"));

    assert_eq!(
        (run.exit, &run.out),
        (Exit::Findings, &released.recorded.printed)
    );
    assert_eq!(heads(&run.out), ["[release] releases/0.2.0.toml:1"]);
    assert_eq!((released.wrote.len(), released.removed.len()), (0, 0));
    for path in [
        "/r/releases/0.2.0.toml",
        "/r/releases/0.1.2.toml",
        "/r/CHANGELOG.md",
        "/r/Cargo.toml",
    ] {
        assert_eq!(released.recorded.fake.written(path), None, "{path}");
    }
    assert!(!released.recorded.fake.removed("/r/changes/again.toml"));
}

/// The stage finds nothing on a released tree, and finds an entry altered after its release.
///
/// Scenario: on the tree that the first release left, `verify --fast` runs against `main` with one line added to `README.md`, which states no surface; then with one word altered in the text of the first change of `releases/0.1.0.toml`.
///
/// Expected behavior:
/// - the first run prints nothing;
/// - the second prints one `CHANGE-003` finding, at the line of `CHANGELOG.md` that the altered change gives otherwise: line 9, the first change under `### Added`.
#[test]
fn the_stage_finds_an_entry_altered_after_its_release() {
    const NONE: [&str; 0] = [];

    assert_eq!(
        replayed(include_str!("../../cases/changelog/release-kept.txt")),
        NONE
    );
    assert_eq!(
        replayed(include_str!("../../cases/changelog/release-altered.txt")),
        ["[CHANGE-003] CHANGELOG.md:9"]
    );
}

/// A release is a change in which the stage finds nothing: the files that it gathered leave `changes/` with it.
///
/// Scenario: the first release, with its five waiting files removed and its entry and its page added, is judged by `verify --fast` against the tree before it.
///
/// Expected behavior:
/// - the run prints nothing: no removal is a finding, and the page is what the entry gives.
#[test]
fn a_release_is_a_change_in_which_the_stage_finds_nothing() {
    const NONE: [&str; 0] = [];

    assert_eq!(
        replayed(include_str!("../../cases/changelog/release-made.txt")),
        NONE
    );
}
