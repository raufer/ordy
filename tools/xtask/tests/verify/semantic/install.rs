// SPDX-License-Identifier: MIT OR Apache-2.0
//! The install of perch from its lock: the command's own first step, taken
//! once for a lock's contents and only when a question is owed, and what
//! each of its failures becomes.

use std::path::{Path, PathBuf};

use xtask::finding::Exit;

use crate::fake::perch::PERCH;
use crate::fake::{Answer, Fake, tool_lines};
use crate::semantic::far::{Far, HEAD, INSTALLS, PATH, RULE, RULES, ran};

/// The command line of npm's part of an install.
const NPM: &str = "npm ci --ignore-scripts --no-audit --no-fund";

/// What ends the command line of the parsers' part of an install.
const PARSERS: &str = " python rust";

/// What the fix of a failed install says.
const AGAIN: &str = "— fix: Run `cargo xtask doctor` to see that the pin's files agree and that Node is there; then run the command again. With no network, npm installs only what its own cache holds.";

/// What a program of an install printed on standard error in the real
/// run that the case names `title`.
fn printed(title: &str) -> String {
    let case = include_str!("../cases/semantic/install.txt");
    let found = case
        .split("\n=== ")
        .skip(1)
        .find(|section| section.starts_with(title))
        .unwrap_or_default();
    found
        .split_once('\n')
        .map_or_else(String::new, |(_, body)| body.to_owned())
}

/// A program of an install that ended with exit 1 after printing `stderr`.
fn failing(stderr: &str) -> Answer {
    Answer::Exits(1, String::new(), stderr.to_owned())
}

/// The first question that a run owes installs perch from its lock, in a
/// folder of the target directory, and then scans.
///
/// Scenario: a change edits one file under the stand-in rule on the clean
/// machine, where nothing is installed.
///
/// Expected behavior:
/// - one folder is installed into, directly under the folder of installs
///   in the target directory;
/// - the folder holds a copy of each of the pin's three files, as the tree
///   has them;
/// - `npm ci --ignore-scripts --no-audit --no-fund` is started once, in
///   that folder;
/// - the parsers' step is started once, by `node`, in that folder, for
///   `python` and `rust`, after npm and before the scan;
/// - the folder's marker is written, after the copies.
#[test]
fn the_first_question_that_a_run_owes_installs_perch_from_its_lock() {
    let far = Far::changed(RULE, HEAD);

    let run = ran("semantic", &far);

    assert_eq!(run.exit, Exit::Clean);
    let folders = far.installs();
    assert_eq!(folders.len(), 1);
    let folder = &folders[0];
    assert_eq!(folder.parent(), Some(Path::new(INSTALLS)));
    for (path, text) in PERCH {
        let name = path.rsplit('/').next().unwrap_or_default();
        let copy = folder.join(name).to_string_lossy().into_owned();
        assert_eq!(far.wrote(&copy).as_deref(), Some(text), "{name}");
    }
    assert_eq!(far.fake.lines(NPM), [NPM]);
    assert_eq!(far.fake.folders(NPM), std::slice::from_ref(folder));
    assert_eq!(far.fake.lines(PARSERS).len(), 1);
    assert_eq!(far.fake.folders(PARSERS), std::slice::from_ref(folder));
    let order: Vec<&str> = far
        .fake
        .lines("")
        .iter()
        .filter_map(|line| {
            [("npm", NPM), ("parsers", PARSERS), ("scan", " scan ")]
                .into_iter()
                .find(|(_, key)| line.contains(key))
                .map(|(step, _)| step)
        })
        .collect();
    assert_eq!(order, ["npm", "parsers", "scan"]);
    let written = far.paths();
    let marker = written
        .iter()
        .position(|path| *path == folder.join("installed"));
    let copies = written
        .iter()
        .rposition(|path| path.ends_with("parsers.json"));
    assert!(marker.is_some() && marker > copies, "{written:?}");
}

/// The parsers' step and every scan are kept to the install.
///
/// Scenario: a change edits one file under the stand-in rule on the clean
/// machine. The members are the parsers' step of the install and the scan.
///
/// Expected behavior:
/// - each finds the parser pack's folder of parsers set to the install's
///   folder;
/// - each finds the pack's manifest set to the folder's copy of
///   `parsers.json`, as a `file://` address;
/// - the scan starts the install's own perch, `node_modules/.bin/perch`
///   in the install's folder.
#[test]
fn the_parsers_step_and_every_scan_are_kept_to_the_install() {
    let far = Far::changed(RULE, HEAD);

    ran("semantic", &far);

    let folder = far.installs().first().cloned().unwrap_or_default();
    let shown = folder.to_string_lossy().into_owned();
    for key in [PARSERS, " scan "] {
        assert_eq!(
            far.fake.found(key, "TREE_SITTER_LANGUAGE_PACK_CACHE_DIR"),
            [Some(shown.clone())],
            "{key}"
        );
        assert_eq!(
            far.fake
                .found(key, "TREE_SITTER_LANGUAGE_PACK_MANIFEST_URL"),
            [Some(format!("file://{shown}/parsers.json"))],
            "{key}"
        );
    }
    let scans = far.fake.lines(" scan ");
    assert_eq!(scans.len(), 1);
    assert!(
        scans[0].contains(&format!(" 150000 {shown}/node_modules/.bin/perch scan ")),
        "{}",
        scans[0]
    );
}

/// An install that is whole is not made again, and a lock that changed is
/// installed in a folder of its own.
///
/// Scenario: a change's file is asked about; the file is then edited, so
/// that a second run owes a question, and asked about again; then the lock
/// gains one line, and the file is asked about a third time.
///
/// Expected behavior:
/// - after the second run npm was started once in all, and the parsers'
///   step once;
/// - after the third run two folders are installed into, and they differ.
#[test]
fn an_install_that_is_whole_is_not_made_again_and_a_changed_lock_is_installed_anew() {
    let far = Far::changed(RULE, HEAD);

    ran("semantic", &far);
    let far = far.later(|fake| fake.with_file(&format!("/r/{PATH}"), "// The head, edited.\n"));
    ran("semantic", &far);
    let (npm, parsers) = (far.fake.lines(NPM).len(), far.fake.lines(PARSERS).len());
    let far = far.later(|fake| fake.with_file(PERCH[1].0, &format!("{}\n", PERCH[1].1)));
    ran("semantic", &far);

    assert_eq!((npm, parsers), (1, 1));
    let folders = far.installs();
    assert_eq!(folders.len(), 2);
    assert_ne!(folders[0], folders[1]);
}

/// A run that owes no question installs nothing.
///
/// Scenario: the members are two runs on the clean machine: one in a tree
/// with no rule in force, and one whose change edits a document that the
/// stand-in rule, of the Rust files of `crates/`, does not cover; the tree
/// holds one such Rust file, which the change leaves as it is.
///
/// Expected behavior:
/// - each exits 0;
/// - neither starts npm, nor Node.
#[test]
fn a_run_that_owes_no_question_installs_nothing() {
    let unruled = Far::on(Fake::clean().in_git(&format!("M\0{PATH}\0"), ""));
    let uncovered = Far::on(
        Fake::clean()
            .in_git("M\0docs/page.md\0", "")
            .with_file(RULES, RULE)
            .with_file(&format!("/r/{PATH}"), "// A file.\n")
            .with_file("/r/docs/page.md", "A page.\n"),
    );
    for far in [unruled, uncovered] {
        let run = ran("semantic", &far);

        assert_eq!(run.exit, Exit::Clean);
        assert_eq!(far.fake.lines("npm "), Vec::<String>::new());
        assert_eq!(far.fake.lines("node "), Vec::<String>::new());
    }
}

/// A run whose every answer is kept installs nothing, though no install
/// is there.
///
/// Scenario: a change's file is asked about, and its answer kept; the
/// folder of the installs is then taken away, and the same change is
/// asked about again.
///
/// Expected behavior:
/// - the second run exits 0, and starts no scan of its own;
/// - npm is started once in all, by the first run.
#[test]
fn a_run_whose_every_answer_is_kept_installs_nothing() {
    let far = Far::changed(RULE, HEAD);

    ran("semantic", &far);
    let scans = far.scans();
    let far = far.uninstalled();
    let second = ran("semantic", &far);

    assert_eq!(second.exit, Exit::Clean);
    assert_eq!((scans, far.scans()), (1, 1));
    assert_eq!(far.fake.lines(NPM).len(), 1);
}

/// An install that cannot be made is a failed tool, nothing is asked, and
/// the next run tries again.
///
/// Scenario: the members are four installs for a change whose one test
/// would be asked about: npm ends with what it printed, in a real run,
/// with no network and an empty cache; npm ends with what it printed when
/// a package did not match the lock's integrity; the parsers' step ends
/// with what it printed when a bundle did not match its SHA-256; and `npm`
/// is not on `PATH`. Each is run twice.
///
/// Expected behavior:
/// - each run exits 2, with nothing on standard output;
/// - the one failed tool is the program that failed, and its line is
///   exactly the one below for it: the folder, the program's own words
///   without npm's line on its log, and the fix;
/// - no scan is started, and the folder's marker is not written;
/// - the second run starts the install again: npm is asked for twice.
#[test]
fn an_install_that_cannot_be_made_is_a_failed_tool_and_nothing_is_asked() {
    let members = [
        (
            NPM,
            failing(&printed("offline")),
            "tool `npm` failed: `npm ci` failed while `perch` was installed from its lock in `FOLDER`. It printed: code ENOTCACHED request to https://registry.npmjs.org/yaml/-/yaml-2.9.1.tgz failed: cache mode is 'only-if-cached' but no cached response is available.",
        ),
        (
            NPM,
            failing(&printed("integrity")),
            "tool `npm` failed: `npm ci` failed while `perch` was installed from its lock in `FOLDER`. It printed: code EINTEGRITY sha512-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA== integrity checksum failed when using sha512: wanted sha512-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA== but got sha512-3NxN8+78OdzbT7C/WjGsyfPAtJaN3FNDsWxv7Y7mcDsT/oOmgW8BpyQQFFBnvZE3j9Y2Sdz1ULFLezL7Eb2yFw==. (112114 bytes).",
        ),
        (
            PARSERS,
            failing(&printed("parsers")),
            "tool `node` failed: `node` failed while `perch` was installed from its lock in `FOLDER`. It printed: Checksum mismatch for 'https://github.com/xberg-io/tree-sitter-language-pack/releases/download/v1.22.1/parsers-macos-arm64.tar.zst': expected 0000000000000000000000000000000000000000000000000000000000000000, got 9931ad24c0714c6ebe73554f8ad981928902d3d4ea0b2bcd6365078591f47705.",
        ),
        (
            NPM,
            Answer::Missing,
            "tool `npm` failed: `npm ci` failed while `perch` was installed from its lock in `FOLDER`. The program `npm` was not found on `PATH`.",
        ),
    ];
    for (key, answer, said) in members {
        let far = Far::changed(RULE, HEAD).later(|fake| fake.answering(key, answer));

        let first = ran("semantic", &far);
        let second = ran("semantic", &far);

        let folder: PathBuf = far.fake.folders(NPM).first().cloned().unwrap_or_default();
        let line = format!(
            "{} {AGAIN}",
            said.replace("FOLDER", &folder.to_string_lossy())
        );
        for run in [&first, &second] {
            assert_eq!((run.exit, run.out.len()), (Exit::ToolFailed, 0), "{said}");
            assert_eq!(tool_lines(&run.err), [line.as_str()], "{said}");
        }
        assert_eq!(far.scans(), 0, "{said}");
        assert!(far.wrote("installed").is_none(), "{said}");
        assert_eq!(far.fake.lines(NPM).len(), 2, "{said}");
    }
}

/// An install whose perch is not at the pin is refused, and nothing is
/// asked.
///
/// Scenario: npm installs with success, and the perch that it leaves in
/// the folder says that it is 0.5.0, where the pin is 0.5.2.
///
/// Expected behavior:
/// - the exit is 2, with nothing on standard output;
/// - the one failed tool is `perch`, and its line is exactly the one
///   below: the folder, the version found and the pin;
/// - no scan is started.
#[test]
fn an_install_whose_perch_is_not_at_the_pin_is_refused() {
    let far = Far::changed(RULE, HEAD).installing("0.5.0");

    let run = ran("semantic", &far);

    let folder = far.installs().first().cloned().unwrap_or_default();
    assert_eq!((run.exit, run.out.len()), (Exit::ToolFailed, 0));
    assert_eq!(
        tool_lines(&run.err),
        [format!(
            "tool `perch` failed: The install in `{}` holds `@lakeday/perch` at 0.5.0, and the pin is 0.5.2. — fix: Remove the folder `xtask/semantic/perch` under the target directory, run `cargo xtask doctor`, and run the command again.",
            folder.display()
        )]
    );
    assert_eq!(far.scans(), 0);
}

/// A file of the pin that cannot be read is a failed tool, and nothing is
/// installed.
///
/// Scenario: a change's one test would be asked about, and the machine
/// holds no `parsers.json` in the folder of the pin.
///
/// Expected behavior:
/// - the exit is 2;
/// - the one failed tool is `xtask`, and its line names the file;
/// - npm is not started.
#[test]
fn a_file_of_the_pin_that_cannot_be_read_is_a_failed_tool_and_nothing_is_installed() {
    let far = Far::changed(RULE, HEAD).later(|mut fake| {
        fake.files.retain(|(path, _)| path != Path::new(PERCH[2].0));
        fake
    });

    let run = ran("semantic", &far);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: `tools/xtask/perch/parsers.json`, a file of the pin of `perch`, cannot be read: No such file or directory. — fix: Restore the file as the repository holds it."
        ]
    );
    assert_eq!(far.fake.lines("npm "), Vec::<String>::new());
}
