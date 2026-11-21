// SPDX-License-Identifier: MIT OR Apache-2.0
//! What perch is shown, and where: the view of one file, a repository of
//! its own under the target directory, which no program started for it can
//! leave.

use std::path::Path;

use xtask::finding::Exit;
use xtask::system::System;

use xtask::semantic::view::View;

use crate::fake::{Answer, Fake, exits, tool_lines};
use crate::semantic::far::{Far, HEAD, PATH, RULE, planted, ran};

/// The folder that every view lies under.
const VIEWS: &str = "/r/target/xtask/semantic/views";

/// The stand-in rule, sending the nearest `AGENTS.md` with each unit.
fn with_document() -> String {
    RULE.replace("  each: test\n", "  each: test\n  context: AGENTS.md\n")
}

/// The view holds the file, the rule written for that file alone, and the
/// rule's document, and everything is written under the target directory.
///
/// Scenario: a change edits one file under a rule that sends the nearest
/// `AGENTS.md`, which stands two folders above the file, at `crates/`; the
/// file's test is quiet.
///
/// Expected behavior:
/// - the view's rules are exactly the text below, a list in YAML's flow
///   form, which is JSON: the rule's `where` is the file's path, it states
///   no `min`, and its gate is `false` though the rule gates;
/// - the view's attributes declare every file of it neither generated nor
///   vendored;
/// - the view holds the file's text at the file's path;
/// - it holds the document at the document's path;
/// - every path that the tool wrote lies under `/r/target/xtask/semantic`.
#[test]
fn the_view_holds_the_file_its_rule_and_the_rule_s_document() {
    let far = Far::changed(&with_document(), HEAD)
        .later(|fake| fake.with_file("/r/crates/AGENTS.md", "The crates.\n"));

    let run = ran("semantic", &far);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        far.wrote(".perch/rules/asked.yaml").as_deref(),
        Some(
            "[{\"context\":\"AGENTS.md\",\"each\":\"test\",\"ensure\":\"Every outcome that the list names is asserted.\",\"gate\":false,\"name\":\"TEST-005.outcomes\",\"where\":\"crates/a/src/lib.rs\"}]\n"
        )
    );
    assert_eq!(
        far.wrote(".gitattributes").as_deref(),
        Some("* -linguist-generated -linguist-vendored\n")
    );
    assert_eq!(far.wrote(PATH).as_deref(), Some(HEAD));
    assert_eq!(
        far.wrote("crates/AGENTS.md").as_deref(),
        Some("The crates.\n")
    );
    for path in far.paths() {
        assert!(
            path.starts_with("/r/target/xtask/semantic"),
            "{}",
            path.display()
        );
    }
}

/// Every program started for a view is confined to it.
///
/// Scenario: a change edits one file under the stand-in rule, and the
/// tool is started with `GIT_INDEX_FILE` and `GIT_DIR` set, as inside a
/// hook of git. The members are the five commands of git that make the
/// view (`init`, `add`, `write-tree`, `commit-tree`, `update-ref`) and the
/// scan.
///
/// Expected behavior:
/// - each of the six is started once, in one folder directly under the
///   folder of the views;
/// - each finds `GIT_DIR` set to `.git` in that folder, and
///   `GIT_WORK_TREE` to the folder;
/// - each is started without `GIT_INDEX_FILE`.
#[test]
fn every_program_started_for_a_view_is_confined_to_it() {
    let far = Far::changed(RULE, HEAD).later(|fake| {
        fake.with_var("GIT_INDEX_FILE", "/r/.git/index.lock")
            .with_var("GIT_DIR", "/r/.git")
    });

    let run = ran("semantic", &far);

    assert_eq!(run.exit, Exit::Clean);
    for command in [
        "git init --quiet",
        "git add --force -- .perch/rules/asked.yaml .gitattributes crates/a/src/lib.rs",
        "git write-tree",
        "git commit-tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904 -m view",
        "git update-ref HEAD 1111111111111111111111111111111111111111",
        " scan crates/a/src/lib.rs ",
    ] {
        let folders = far.fake.folders(command);
        assert_eq!(folders.len(), 1, "{command}");
        let folder = &folders[0];
        assert_eq!(folder.parent(), Some(Path::new(VIEWS)), "{command}");
        assert_eq!(
            far.fake.found(command, "GIT_DIR"),
            [Some(folder.join(".git").to_string_lossy().into_owned())],
            "{command}"
        );
        assert_eq!(
            far.fake.found(command, "GIT_WORK_TREE"),
            [Some(folder.to_string_lossy().into_owned())],
            "{command}"
        );
        assert_eq!(
            far.fake.found(command, "GIT_INDEX_FILE"),
            [None],
            "{command}"
        );
    }
}

/// The scan is started through Node, within the time limit, as recorded.
///
/// Scenario: a change edits one file under the stand-in rule; the recorded
/// case holds the command of a real scan, its install's folder written
/// `/p`.
///
/// Expected behavior:
/// - the recorded case holds the command below, of the file
///   `sample/totals.rs`;
/// - one scan is started, by `node`, whose command line ends with the
///   limit of 150000 milliseconds and then that command, of the change's
///   file and from the folder that was installed into: the install's
///   perch, `scan`, the file, the filter that keeps perch to the rules, a
///   floor of 0, every row, and JSON.
#[test]
fn the_scan_is_started_through_node_within_the_time_limit() {
    let recorded = include_str!("../cases/semantic/report.txt");
    let command =
        "/p/node_modules/.bin/perch scan sample/totals.rs --filter type=lint --min 0 --all --json";
    assert!(recorded.contains(&format!("\n=== {command}: exit 0\n")));
    let far = Far::changed(RULE, HEAD);

    ran("semantic", &far);

    let folder = far.installs().first().cloned().unwrap_or_default();
    let expected = command
        .replacen("/p", &folder.to_string_lossy(), 1)
        .replace("sample/totals.rs", PATH);
    let started = far.fake.lines(" scan ");
    assert_eq!(started.len(), 1);
    assert!(
        started[0].starts_with("node -e const{spawn}="),
        "{}",
        started[0]
    );
    assert!(
        started[0].ends_with(&format!(" 150000 {expected}")),
        "{}",
        started[0]
    );
}

/// A git that fails in the view is a failed tool, and is not run outside
/// the view.
///
/// Scenario: the members are two failures while the view of a change's
/// one file is made: `git add` ends with exit 128, and `git write-tree`
/// ends with exit 0 and names no object. The test would fire.
///
/// Expected behavior:
/// - each exits 2, with one failed tool, `git`, whose line names the
///   command and says what git did;
/// - no scan is started;
/// - every `git add` that was started found `GIT_DIR` set.
#[test]
fn a_git_that_fails_in_the_view_is_a_failed_tool() {
    let members = [
        (
            "git add",
            Answer::Exits(
                128,
                String::new(),
                "fatal: unable to write new index file\n".to_owned(),
            ),
            "tool `git` failed: `git add` failed while a view for perch was made in `",
            "It printed: fatal: unable to write new index file",
        ),
        (
            "git write-tree",
            exits(0, ""),
            "tool `git` failed: `git write-tree` failed while a view for perch was made in `",
            "It named no object.",
        ),
    ];
    for (command, answer, opens, says) in members {
        let far = Far::changed(RULE, HEAD)
            .later(|fake| fake.answering(command, answer))
            .scanning("The head.", planted(0.86));

        let run = ran("semantic", &far);

        assert_eq!(run.exit, Exit::ToolFailed, "{command}");
        let failed = tool_lines(&run.err);
        assert_eq!(failed.len(), 1, "{command}");
        assert!(failed[0].starts_with(opens), "{}", failed[0]);
        assert!(failed[0].contains(says), "{}", failed[0]);
        assert_eq!(far.scans(), 0, "{command}");
        for found in far.fake.found("git add", "GIT_DIR") {
            assert!(found.is_some(), "{command}");
        }
    }
}

/// A view is removed when its scan has ended, however it ended.
///
/// Scenario: the members are three ends of the scan of a change's one
/// file: perch answers; perch ends with its words for a refused
/// connection; and perch ends with its words for a refused key.
///
/// Expected behavior:
/// - each removes one folder, the one that the scan was started in,
///   directly under the folder of the views;
/// - the file that the view held no longer reads there.
#[test]
fn a_view_is_removed_when_its_scan_has_ended_however_it_ended() {
    let ended = |stderr: &str| Answer::Exits(1, String::new(), format!("{stderr}\n"));
    let members = [
        planted(0.2),
        ended("perch: nothing could be read: 4 failed; last error: fetch failed"),
        ended("perch: System One request failed with HTTP 401: {}"),
    ];
    for (member, answer) in members.into_iter().enumerate() {
        let far = Far::changed(RULE, HEAD).scanning("The head.", answer);

        ran("semantic", &far);

        let scanned = far.fake.folders(" scan ");
        assert_eq!(scanned.len(), 1, "{member}");
        assert_eq!(far.removed(), scanned, "{member}");
        assert_eq!(scanned[0].parent(), Some(Path::new(VIEWS)), "{member}");
        assert!(far.read(&scanned[0].join(PATH)).is_err(), "{member}");
    }
}

/// A view that cannot be removed is a failed tool.
///
/// Scenario: a change's one test is quiet, and the machine refuses to
/// remove the folder of the view after the scan.
///
/// Expected behavior:
/// - the exit is 2, and nothing is printed on standard output;
/// - the one failure is of `xtask`: the view cannot be removed after its
///   scan, with the machine's reason.
#[test]
fn a_view_that_cannot_be_removed_is_a_failed_tool() {
    let far = Far::changed(RULE, HEAD).keeping_folders();

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.out.len()), (Exit::ToolFailed, 0));
    let failed = tool_lines(&run.err);
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(
        failed[0].starts_with("tool `xtask` failed: The view `/r/target/xtask/semantic/views/")
            && failed[0].contains("` cannot be removed after its scan: Directory not empty."),
        "{}",
        failed[0]
    );
}

/// The writer of a view refuses a path that leaves the view, or names
/// git's own folder, whoever calls it.
///
/// Scenario: the members are twelve paths, each given to the writer beside
/// a sound file: one from the machine's root, two from a drive, three that
/// climb out with `..`, one of them written with `\`, three with a part
/// `.git`, one of them in capitals, one with a part `.`, one with an empty
/// part, and an empty path. A thirteenth view holds one path twice.
///
/// Expected behavior:
/// - each is a failed tool of `xtask`, which names the path and says that
///   a view holds only files that lie inside it;
/// - nothing is written, the sound file neither, and git is not started.
#[test]
fn the_writer_of_a_view_refuses_a_path_that_leaves_the_view_or_names_git_s_folder() {
    let folder = Path::new("/r/target/xtask/semantic/views/one");
    let sound = ("crates/a/src/lib.rs".to_owned(), HEAD.to_owned());
    let mut members: Vec<(Vec<(String, String)>, &str)> = [
        "/r/outside.rs",
        "C:\\outside.rs",
        "C:outside.rs",
        "../outside.rs",
        "crates/../../outside.rs",
        "..\\outside.rs",
        ".git/config",
        "crates/a/.git/hooks/pre-commit",
        ".GIT/config",
        "crates/./lib.rs",
        "crates//lib.rs",
        "",
    ]
    .into_iter()
    .map(|path| {
        (
            vec![sound.clone(), (path.to_owned(), "planted\n".to_owned())],
            path,
        )
    })
    .collect();
    members.push((vec![sound.clone(), sound.clone()], "crates/a/src/lib.rs"));
    for (files, path) in members {
        let far = Far::on(Fake::clean());

        let refused = View { files }.commit(&far, folder);

        let Err(failure) = refused else {
            panic!("`{path}` is refused");
        };
        assert_eq!(failure.tool, "xtask", "{path}");
        assert!(
            failure.message.starts_with(&format!(
                "A view holds only files that lie inside it, each once, and `{path}` "
            )),
            "{path}: {}",
            failure.message
        );
        assert_eq!(far.paths(), Vec::<std::path::PathBuf>::new(), "{path}");
        assert_eq!(far.fake.lines("git "), Vec::<String>::new(), "{path}");
    }
}
