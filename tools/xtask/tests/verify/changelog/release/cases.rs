// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of the release, replayed.

use std::path::Path;

use xtask::finding::Exit;
use xtask::system::System as _;

use super::machine::{Watched, assert_nothing_was_written, ran};
use super::released::{Released, left, released};
use crate::changelog::{self, replayed};
use crate::fake::{Run, heads};

/// Runs the recorded case on a machine that keeps what it is asked to write and to remove, holds that it was asked for exactly what the real run wrote and removed, in the real run's order, and returns the run with the case.
fn assert_replays_what_the_real_run_did(case: &str) -> (Run, Released) {
    let released = released(case);
    let machine = Watched::over(&released.recorded.fake);

    let run = ran(&released.recorded.args, &machine);

    assert_eq!(machine.wrote(), released.wrote);
    assert_eq!(machine.removed(), released.removed);
    (run, released)
}

/// Holds that the real run of `case` asked cargo and uv whether each lock file was in line, and that each ended with code 0.
fn assert_both_lock_files_were_in_line_in_the_real_run(case: &str) {
    for asked in [
        "=== $ cargo metadata --locked --format-version 1\nexit 0\n",
        "=== $ uv lock --check\nexit 0\n",
    ] {
        assert!(case.contains(asked), "{asked}");
    }
}

/// Returns the lines of `text` that open with `start`.
fn opening<'t>(text: &'t str, start: &str) -> Vec<&'t str> {
    text.lines()
        .filter(|line| line.starts_with(start))
        .collect()
}

/// Returns each line of the file at `path` that the run of `released` rewrote, as it was and as it is.
fn rewritten(released: &Released, path: &str) -> Vec<(String, String)> {
    let before = released
        .recorded
        .fake
        .read(Path::new(path))
        .unwrap_or_default();
    let after = released
        .wrote
        .iter()
        .find(|(file, _)| file == path)
        .map_or_else(String::new, |(_, text)| text.clone());
    before
        .lines()
        .zip(after.lines())
        .filter(|(was, is)| was != is)
        .map(|(was, is)| (was.to_owned(), is.to_owned()))
        .collect()
}

/// Returns the paths that the real run of `released` wrote, in order.
fn wrote(released: &Released) -> Vec<&str> {
    released
        .wrote
        .iter()
        .map(|(path, _)| path.as_str())
        .collect()
}

/// A first release gathers the five waiting files into the entry of the version that the manifest states, and raises no number.
///
/// Scenario: on a copy of this tree, five files wait under `changes/`, each of the kind `added`, no entry exists, and the root's manifest states `0.1.0`; `release --day 2026-11-21` runs.
///
/// Expected behavior:
/// - it exits clean and prints the one line that the real run printed: the entry of `0.1.0` of that day as JSON, with the five changes in the order of their names;
/// - it writes exactly what the real run wrote, the entry `releases/0.1.0.toml` and `CHANGELOG.md`, and no manifest;
/// - the page has the one heading `## 0.1.0 - 2026-11-21`, the one kind `### Added` and five changes;
/// - it removes the five files, in the order of their names;
/// - in the real run cargo and uv each found its lock file in line, and no program was started to rewrite one;
/// - its note says what it did.
#[test]
fn a_first_release_gathers_the_five_waiting_files_and_raises_no_number() {
    let case = include_str!("../../cases/changelog/release-first.txt");
    let (run, released) = assert_replays_what_the_real_run_did(case);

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
    assert_eq!(
        wrote(&released),
        ["/r/releases/0.1.0.toml", "/r/CHANGELOG.md"]
    );
    let page = &released.wrote[1].1;
    assert_eq!(opening(page, "## "), ["## 0.1.0 - 2026-11-21"]);
    assert_eq!(opening(page, "### "), ["### Added"]);
    assert_eq!(opening(page, "- ").len(), 5);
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
    assert_both_lock_files_were_in_line_in_the_real_run(case);
    assert!(!case.contains("=== $ cargo update"));
    assert!(!case.contains("=== $ uv lock\n"));
    assert_eq!(
        run.err,
        [
            "note: `release` gathered 5 file(s) of `changes/` into `releases/0.1.0.toml` for 2026-11-21, wrote `CHANGELOG.md`, left the program at `0.1.0`, as `Cargo.toml` states it, and found the lock files in line."
        ]
    );
}

/// The command run again on the released tree writes nothing.
///
/// Scenario: the real command was run a second time on the tree that the first release left, where no file waits; the case is replayed. Then the command runs on the machine of the first release as that release left it.
///
/// Expected behavior:
/// - each run exits with findings and prints the one `[release]` finding at `changes`, that no file waits;
/// - neither writes or removes a file, as the real run did not.
#[test]
fn the_command_run_again_on_the_released_tree_writes_nothing() {
    let (again, released) = assert_replays_what_the_real_run_did(include_str!(
        "../../cases/changelog/release-again.txt"
    ));
    let after = left(super::released::released(include_str!(
        "../../cases/changelog/release-first.txt"
    )));
    let machine = Watched::over(&after);

    let second = ran("release --day 2026-11-21", &machine);

    for run in [&again, &second] {
        assert_eq!(run.exit, Exit::Findings);
        assert_eq!(heads(&run.out), ["[release] changes:1"]);
    }
    assert_eq!(again.out, released.recorded.printed);
    assert_eq!((released.wrote.len(), released.removed.len()), (0, 0));
    assert_nothing_was_written(&machine);
}

/// A release after the first, whose files do not break, is the next patch: it raises the product's version and N wherever each is stated, and leaves both lock files in line.
///
/// Scenario: on the tree that the first release left, one file of the kind `fixed` waits that does not break, the root's manifest states the product at `0.1.0`, and the crates that are no host state `0.0.1`; `release --day 2026-11-28` runs.
///
/// Expected behavior:
/// - it exits clean and prints the line that the real run printed, the entry of `0.1.1`;
/// - it writes exactly what the real run wrote, in its order: the entry, the page, the root's manifest, the manifests of `cli` and of `formats`, and the Python package's project file and module;
/// - the page lists `0.1.1` above `0.1.0`;
/// - the root's manifest changes in three lines: the product to `0.1.1`, and the two requirements on the workspace's own crates to `0.0.2`; each crate's manifest changes in its one line of `version`, and the Python package's files state `0.1.1` in three places;
/// - it removes the one file;
/// - the real run started `cargo update --workspace` and `uv lock`, and then cargo and uv each found its lock file in line.
#[test]
fn a_later_release_whose_files_do_not_break_is_the_next_patch_and_raises_each_number() {
    let case = include_str!("../../cases/changelog/release-patch.txt");
    let (run, released) = assert_replays_what_the_real_run_did(case);
    let pair = |was: &str, is: &str| (was.to_owned(), is.to_owned());

    assert_eq!(
        (run.exit, &run.out),
        (Exit::Clean, &released.recorded.printed)
    );
    assert_eq!(
        wrote(&released),
        [
            "/r/releases/0.1.1.toml",
            "/r/CHANGELOG.md",
            "/r/Cargo.toml",
            "/r/crates/faces/cli/Cargo.toml",
            "/r/crates/formats/Cargo.toml",
            "/r/python/pyproject.toml",
            "/r/python/src/importa/version.py"
        ]
    );
    assert_eq!(
        opening(&released.wrote[1].1, "## "),
        ["## 0.1.1 - 2026-11-28", "## 0.1.0 - 2026-11-21"]
    );
    assert_eq!(
        rewritten(&released, "/r/Cargo.toml"),
        [
            pair("version = \"0.1.0\"", "version = \"0.1.1\""),
            pair(
                "cli = { package = \"importa-cli\", path = \"crates/faces/cli\", version = \"0.0.1\" }",
                "cli = { package = \"importa-cli\", path = \"crates/faces/cli\", version = \"0.0.2\" }"
            ),
            pair(
                "formats = { package = \"importa-formats\", path = \"crates/formats\", version = \"0.0.1\" }",
                "formats = { package = \"importa-formats\", path = \"crates/formats\", version = \"0.0.2\" }"
            ),
        ]
    );
    for manifest in [
        "/r/crates/faces/cli/Cargo.toml",
        "/r/crates/formats/Cargo.toml",
    ] {
        assert_eq!(
            rewritten(&released, manifest),
            [pair("version = \"0.0.1\"", "version = \"0.0.2\"")],
            "{manifest}"
        );
    }
    assert_eq!(
        rewritten(&released, "/r/python/pyproject.toml"),
        [
            pair("version = \"0.1.0\"", "version = \"0.1.1\""),
            pair(
                "dependencies = [\"importa-cli==0.1.0\"]",
                "dependencies = [\"importa-cli==0.1.1\"]"
            ),
        ]
    );
    assert_eq!(
        rewritten(&released, "/r/python/src/importa/version.py"),
        [pair(
            "VERSION: Final = \"0.1.0\"",
            "VERSION: Final = \"0.1.1\""
        )]
    );
    assert_eq!(released.removed, ["/r/changes/wider-refusal.toml"]);
    for started in [
        "=== $ cargo update --workspace\nexit 0\n",
        "=== $ uv lock\nexit 0\n",
    ] {
        assert!(case.contains(started), "{started}");
    }
    assert_both_lock_files_were_in_line_in_the_real_run(case);
    assert_eq!(
        run.err,
        [
            "note: `release` gathered 1 file(s) of `changes/` into `releases/0.1.1.toml` for 2026-11-28, wrote `CHANGELOG.md`, raised the program from `0.1.0` to `0.1.1` in 5 file(s), and found the lock files in line."
        ]
    );
}

/// A release after the first, one of whose files breaks, is the next minor, and raises N by one.
///
/// Scenario: on the tree that the patch left, two files wait, of which the one of the kind `removed` states `breaks = true`, the root's manifest states the product at `0.1.1`, and the crates that are no host state `0.0.2`; `release --day 2026-12-05` runs.
///
/// Expected behavior:
/// - it exits clean and prints the line that the real run printed, the entry of `0.2.0`;
/// - it writes exactly what the real run wrote: seven files, the entry `releases/0.2.0.toml` first;
/// - the page lists `0.2.0` first, and under it `### Changed` and then `### Removed`, whose one change opens with `**Breaks.**`;
/// - the root's manifest states the product at `0.2.0`, and the crate `cli` states `0.0.3`;
/// - it removes the two files;
/// - in the real run cargo and uv each found its lock file in line after it.
#[test]
fn a_later_release_one_of_whose_files_breaks_is_the_next_minor() {
    let case = include_str!("../../cases/changelog/release-minor.txt");
    let (run, released) = assert_replays_what_the_real_run_did(case);

    assert_eq!(
        (run.exit, &run.out),
        (Exit::Clean, &released.recorded.printed)
    );
    assert_eq!(released.wrote.len(), 7);
    assert_eq!(released.wrote[0].0, "/r/releases/0.2.0.toml");
    let page = &released.wrote[1].1;
    assert_eq!(
        opening(page, "## "),
        [
            "## 0.2.0 - 2026-12-05",
            "## 0.1.1 - 2026-11-28",
            "## 0.1.0 - 2026-11-21"
        ]
    );
    assert_eq!(opening(page, "### ")[..2], ["### Changed", "### Removed"]);
    assert_eq!(
        opening(page, "- **Breaks.**"),
        ["- **Breaks.** The line no longer carries `fix`. [`output.v1`, `importa describe`]"]
    );
    assert_eq!(
        rewritten(&released, "/r/Cargo.toml")[0],
        (
            "version = \"0.1.1\"".to_owned(),
            "version = \"0.2.0\"".to_owned()
        )
    );
    assert_eq!(
        rewritten(&released, "/r/crates/faces/cli/Cargo.toml"),
        [(
            "version = \"0.0.2\"".to_owned(),
            "version = \"0.0.3\"".to_owned()
        )]
    );
    assert_eq!(
        released.removed,
        ["/r/changes/a-note.toml", "/r/changes/drop-the-fix.toml"]
    );
    assert_both_lock_files_were_in_line_in_the_real_run(case);
}

/// A release is refused, with nothing written, on a tree that differs from its commit, for a day earlier than the newest entry's, and where the program is below its newest release.
///
/// Scenario: three refusals of the real command are replayed: on the released tree with a waiting file that is not committed; with that file committed, for 20 November 2026, the day before the first release; and, after the minor, with the root's manifest lowered to `0.1.1` while the Python package still states `0.2.0`.
///
/// Expected behavior:
/// - each run exits with findings, prints what the real run printed, and writes and removes nothing, as the real run did not;
/// - the first prints one `[release]` finding at the waiting file;
/// - the second prints one `[release]` finding at the newest entry;
/// - the third prints one `CHANGE-003` finding at the root's manifest, and one `[release]` finding for each of the three places of the Python package.
#[test]
fn a_release_is_refused_on_a_tree_that_differs_for_an_earlier_day_and_below_the_newest_release() {
    for (case, expected) in [
        (
            include_str!("../../cases/changelog/release-dirty.txt"),
            vec!["[release] changes/wider-refusal.toml:1"],
        ),
        (
            include_str!("../../cases/changelog/release-earlier.txt"),
            vec!["[release] releases/0.1.0.toml:1"],
        ),
        (
            include_str!("../../cases/changelog/release-lowered.txt"),
            vec![
                "[CHANGE-003] Cargo.toml:24",
                "[release] python/pyproject.toml:8",
                "[release] python/pyproject.toml:16",
                "[release] python/src/importa/version.py:7",
            ],
        ),
    ] {
        let (run, released) = assert_replays_what_the_real_run_did(case);

        assert_eq!(
            (run.exit, &run.out),
            (Exit::Findings, &released.recorded.printed)
        );
        assert_eq!(heads(&run.out), expected);
        assert_eq!((released.wrote.len(), released.removed.len()), (0, 0));
    }
}

/// A release is a change in which the stage finds nothing, and so is a change to the released tree that touches no release.
///
/// Scenario: `verify --fast` judges the first release, with its five waiting files removed and its entry and its page added, against the tree before it; then, on the tree that the release left, one line added to `README.md`, which states no surface.
///
/// Expected behavior:
/// - in each, the run prints and exits as the real run did: clean;
/// - in each, the stage's note says that it ran, with as many findings as the run printed, and no failed tool;
/// - no finding: no removal is a finding, the page is what the entry gives, and the program's version is the entry's.
#[test]
fn a_release_is_a_change_in_which_the_stage_finds_nothing() {
    const NONE: [&str; 0] = [];

    let (made, made_printed, made_exited) =
        replayed(include_str!("../../cases/changelog/release-made.txt"));
    let (kept, kept_printed, kept_exited) =
        replayed(include_str!("../../cases/changelog/release-kept.txt"));

    assert_eq!(made.out, made_printed);
    assert_eq!(made.exit, Exit::Clean);
    assert_eq!(made.exit.code(), made_exited);
    assert_eq!(kept.out, kept_printed);
    assert_eq!(kept.exit, Exit::Clean);
    assert_eq!(kept.exit.code(), kept_exited);
    assert!(
        changelog::case::ran(&made, made_printed.len()),
        "{:?}",
        made.err
    );
    assert!(
        changelog::case::ran(&kept, kept_printed.len()),
        "{:?}",
        kept.err
    );
    assert_eq!(heads(&made.out), NONE);
    assert_eq!(heads(&kept.out), NONE);
}

/// The stage finds a released entry that a change alters, whether or not the page is altered with it.
///
/// Scenario: on the tree that the first release left, `verify --fast` runs against `main` with one word altered in the text of the first change of `releases/0.1.0.toml`; then with the same word altered in `CHANGELOG.md` too, so that the page is what the altered entry gives.
///
/// Expected behavior:
/// - in each, the run prints and exits as the real run did: with findings;
/// - in each, the stage's note says that it ran, with as many findings as the run printed, and no failed tool;
/// - the first prints one `CHANGE-003` finding, at line 9 of `CHANGELOG.md`, the first change under `### Added`, and one `CHANGE-004` finding at the entry;
/// - the second prints the `CHANGE-004` finding alone.
#[test]
fn the_stage_finds_a_released_entry_that_a_change_alters() {
    let (altered, altered_printed, altered_exited) =
        replayed(include_str!("../../cases/changelog/release-altered.txt"));
    let (rewritten, rewritten_printed, rewritten_exited) =
        replayed(include_str!("../../cases/changelog/release-rewritten.txt"));

    assert_eq!(altered.out, altered_printed);
    assert_eq!(altered.exit, Exit::Findings);
    assert_eq!(altered.exit.code(), altered_exited);
    assert_eq!(rewritten.out, rewritten_printed);
    assert_eq!(rewritten.exit, Exit::Findings);
    assert_eq!(rewritten.exit.code(), rewritten_exited);
    assert!(
        changelog::case::ran(&altered, altered_printed.len()),
        "{:?}",
        altered.err
    );
    assert!(
        changelog::case::ran(&rewritten, rewritten_printed.len()),
        "{:?}",
        rewritten.err
    );
    assert_eq!(
        heads(&altered.out),
        [
            "[CHANGE-003] CHANGELOG.md:9",
            "[CHANGE-004] releases/0.1.0.toml:1"
        ]
    );
    assert_eq!(
        heads(&rewritten.out),
        ["[CHANGE-004] releases/0.1.0.toml:1"]
    );
}
