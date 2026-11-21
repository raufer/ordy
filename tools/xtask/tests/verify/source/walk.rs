// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files the stage `source` reads, on the fake machine: a `target`
//! that is not cargo's own, a file that several paths lead to, a folder
//! that leads back above itself, a folder that lies deeper than the stage
//! reads, code that enters a crate from a file it does not read or from
//! under cargo's own target directory, and a file of the member that git
//! ignores.

use xtask::stages::source::walk::{Target, reads};

use super::stage::{LIB, PY, copy, machine};
use crate::fake::{Answer, exits, run, tool_lines};
use crate::syntax::read_at;

/// What git is asked for the paths that it ignores.
const IGNORED: &str =
    "git -c core.ignoreCase=false ls-files -z --others --ignored --exclude-standard --directory";

/// A folder named `target` is read when it lacks cargo's mark, and when it
/// does not stand at its crate's root.
///
/// Scenario: the change edits a Rust file of the tool's crate, whose root
/// holds a folder `target` with a Rust file and no file `CACHEDIR.TAG`, and
/// whose source holds a folder `target` with a Rust file and that mark.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the changed file, the
///   file under the marked `target` in the source and the file under the
///   `target` at the root: only a `target` at the crate's root that holds
///   cargo's mark is left out.
#[test]
fn a_target_without_cargo_s_mark_and_a_marked_one_below_the_root_are_read() {
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .with_file("/r/tools/xtask/target/mod.rs", "fn a() {}\n")
        .with_file(
            "/r/tools/xtask/src/target/CACHEDIR.TAG",
            "Signature: 8a477f59\n",
        )
        .with_file("/r/tools/xtask/src/target/kept.rs", "fn a() {}\n");

    run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!(
        "--json=stream -- {} {} {}",
        copy(LIB),
        copy("tools/xtask/src/target/kept.rs"),
        copy("tools/xtask/target/mod.rs")
    )));
}

/// The walk reads a Rust file of a crate, no more than sixty-four folders
/// below its root, and outside cargo's own target directory.
///
/// Scenario: the one function that says what the walk reads is asked for
/// paths from a crate's root, for a crate whose root holds cargo's own
/// target directory and for one whose root holds none: a Rust file in the
/// source; a file of another ending; a file under `target/`; a file under a
/// folder `target` in the source; and a file sixty-four folders down, then
/// one sixty-five down.
///
/// Expected behavior:
/// - the Rust file in the source is read, and the file of another ending
///   is not;
/// - the file under `target/` is read where the root holds no target
///   directory of cargo's, and is not where it holds one;
/// - the file under a `target` in the source is read in both;
/// - the file sixty-four folders down is read, and the one sixty-five down
///   is not.
#[test]
fn the_walk_reads_a_rust_file_within_its_depth_and_outside_cargo_s_own_target() {
    let down = |folders: usize| format!("{}a.rs", "d/".repeat(folders));

    assert!(reads("src/lib.rs", Target::Source));
    assert!(reads("src/lib.rs", Target::Cargo));
    assert!(!reads("src/lib.inc", Target::Source));
    assert!(reads("target/debug/built.rs", Target::Source));
    assert!(!reads("target/debug/built.rs", Target::Cargo));
    assert!(reads("src/target/kept.rs", Target::Cargo));
    assert!(reads(&down(64), Target::Source));
    assert!(!reads(&down(65), Target::Source));
}

/// A file that several paths lead to is read once: at its own path, or at
/// the first of its paths when none of them is its own.
///
/// Scenario: the change edits a Rust file of the tool's crate, whose source
/// holds a folder `a` that leads to the folder `b`, which holds one file;
/// and two folders, `x` and `y`, that both lead to one folder outside the
/// tree, which holds one file.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with three copies: the file
///   of `b` at its own path, though the path under `a` sorts before it; the
///   changed file; and the file outside the tree under `x`, the first of
///   its two paths.
#[test]
fn a_file_that_several_paths_lead_to_is_read_once() {
    let src = "/r/tools/xtask/src";
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .with_file(&format!("{src}/a/one.rs"), "fn a() {}\n")
        .with_file(&format!("{src}/b/one.rs"), "fn a() {}\n")
        .with_file(&format!("{src}/x/out.rs"), "fn a() {}\n")
        .with_file(&format!("{src}/y/out.rs"), "fn a() {}\n")
        .with_link(&format!("{src}/a"), &format!("{src}/b"))
        .with_link(&format!("{src}/x"), "/elsewhere")
        .with_link(&format!("{src}/y"), "/elsewhere");

    run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!(
        "--json=stream -- {} {} {}",
        copy("tools/xtask/src/b/one.rs"),
        copy(LIB),
        copy("tools/xtask/src/x/out.rs")
    )));
}

/// A folder that leads back to a folder above it is not entered, however
/// far its own path goes on.
///
/// Scenario: the change edits a Rust file of the tool's crate, whose source
/// holds a folder `again` that leads back to the source itself, so that the
/// changed file also stands under `again`, and under `again` 65 times over.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the changed file alone;
/// - the stage has no finding of its own: the path that goes round is not
///   taken for a folder too deep to read.
#[test]
fn a_folder_that_leads_back_above_itself_is_not_entered() {
    let src = "/r/tools/xtask/src";
    let round = vec!["again"; 65].join("/");
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .with_file(&format!("{src}/again/lib.rs"), "fn a() {}\n")
        .with_file(&format!("{src}/{round}/lib.rs"), "fn a() {}\n")
        .with_link(&format!("{src}/again"), src);

    let run = run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!("--json=stream -- {}", copy(LIB))));
    assert_eq!(
        run.out
            .iter()
            .filter(|line| line.starts_with("[source]"))
            .count(),
        0
    );
}

/// A folder that lies deeper than the stage reads is the stage's own
/// finding, so that no file of it goes unread in silence.
///
/// Scenario: the change edits a Rust file of the tool's crate, which also
/// holds a Rust file 65 folders below the crate's own folder.
///
/// Expected behavior:
/// - the stage's one finding is exactly the line below: `[source]` at the
///   65th folder, with how deep the stage reads and what to do;
/// - the file in that folder is not given to ast-grep.
#[test]
fn a_folder_that_lies_deeper_than_the_stage_reads_is_its_own_finding() {
    let deep = format!("tools/xtask/{}", vec!["d"; 65].join("/"));
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .with_file(&format!("/r/{deep}/beyond.rs"), "fn a() {}\n");

    let run = run("verify --fast", &fake);

    let own: Vec<&String> = run
        .out
        .iter()
        .filter(|line| line.starts_with("[source]"))
        .collect();
    assert_eq!(
        own,
        [&format!(
            "[source] {deep}:1: The folder lies more than 64 folders below the root of its crate, deeper than the stage `source` reads, so the tests in its files are not judged. — fix: Move its files nearer the root of the crate."
        )]
    );
    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(!scans[0].contains("beyond.rs"));
}

/// One line of ast-grep for the rule `rule`, over the place where `text`,
/// the file `part`, holds `call`, at the line `line` counted from 0. A call
/// of a macro carries what it is given, with its brackets, as `$VALUE`, as
/// the rule `rust-include` gives it.
fn matched(part: &str, text: &str, rule: &str, call: &str, line: usize) -> String {
    let start = text.find(call).unwrap_or_default();
    let end = start + call.len();
    let given = call.find('(').map_or_else(String::new, |open| {
        format!(
            r#""metaVariables":{{"single":{{"VALUE":{{"range":{{"byteOffset":{{"end":{end},"start":{}}}}}}}}}}},"#,
            start + open
        )
    });
    format!(
        r#"{{"file":"{}",{given}"range":{{"byteOffset":{{"end":{end},"start":{start}}},"start":{{"line":{line}}}}},"ruleId":"{rule}"}}"#,
        copy(part)
    )
}

/// An `include!` of a file that the stage does not read is the stage's own
/// finding, through a whole run.
///
/// Scenario: the change edits a Rust file of the tool's crate, which also
/// holds a file of three calls of `include!`: of a Rust file beside it, of
/// a file that ends in `.inc`, and of a Rust file of another crate, three
/// folders up; ast-grep answers with the three calls.
///
/// Expected behavior:
/// - two `[source]` findings, exactly the lines below, at the file's lines
///   2 and 3: the file of another ending, and the file outside the crate;
/// - the Rust file beside it is no finding.
#[test]
fn an_include_of_a_file_that_the_stage_does_not_read_is_its_own_finding() {
    let part = "tools/xtask/src/part.rs";
    let calls = [
        "include!(\"beside.rs\")",
        "include!(\"gen.inc\")",
        "include!(\"../../../crates/formats/src/lib.rs\")",
    ];
    let text = format!("{};\n{};\n{};\n", calls[0], calls[1], calls[2]);
    let mut answer = vec![read_at(&copy(LIB), "rust"), read_at(&copy(part), "rust")];
    for (line, call) in calls.iter().enumerate() {
        answer.push(matched(part, &text, "rust-include", call, line));
    }
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .with_file(&format!("/r/{part}"), &text)
        .answering(
            "/r/target/xtask/source/sgconfig.yml",
            exits(0, &answer.join("\n")),
        );

    let run = run("verify --fast", &fake);

    let own: Vec<&String> = run
        .out
        .iter()
        .filter(|line| line.starts_with("[source]"))
        .collect();
    let fix = "Put the code in a file that ends in `.rs` inside the crate's folder, and declare it with a `mod` line. A crate that must include generated code is given its exception in the change that brings it.";
    assert_eq!(
        own,
        [
            &format!(
                "[source] {part}:2: The `include!` brings code into the crate from `gen.inc`, and the stage reads no such file: code enters a crate only from a file that ends in `.rs` inside the crate's folder and outside cargo's own target directory. — fix: {fix}"
            ),
            &format!(
                "[source] {part}:3: The `include!` brings code into the crate from `../../../crates/formats/src/lib.rs`, and the stage reads no such file: code enters a crate only from a file that ends in `.rs` inside the crate's folder and outside cargo's own target directory. — fix: {fix}"
            ),
        ]
    );
}

/// A name that leads under cargo's own target directory at the crate's
/// root is the stage's own finding, through a whole run.
///
/// Scenario: the change edits a Rust file of the tool's crate, whose root
/// holds a folder `target` with cargo's mark and a Rust file. A file of
/// the crate names that file with a `path` attribute and with `include!`,
/// and a Rust file beside itself with `include!`; ast-grep answers with
/// the three.
///
/// Expected behavior:
/// - ast-grep is started with the two files of the crate's source: the
///   file under the target directory is not read;
/// - two `[source]` findings, at the file's lines 1 and 3, each for the
///   name that leads under the target directory;
/// - the file beside it is no finding.
#[test]
fn a_name_that_leads_under_cargo_s_own_target_is_its_own_finding_in_a_whole_run() {
    let part = "tools/xtask/src/part.rs";
    let named = [
        ("rust-pathed", "path = \"../target/evade.rs\""),
        ("rust-include", "include!(\"../target/evade.rs\")"),
        ("rust-include", "include!(\"beside.rs\")"),
    ];
    let text = format!(
        "#[{}]\nmod evade;\n{};\n{};\n",
        named[0].1, named[1].1, named[2].1
    );
    let mut answer = vec![read_at(&copy(LIB), "rust"), read_at(&copy(part), "rust")];
    for (line, (rule, call)) in [0, 2, 3].into_iter().zip(named) {
        answer.push(matched(part, &text, rule, call, line));
    }
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .with_file(&format!("/r/{part}"), &text)
        .with_file(
            "/r/tools/xtask/target/CACHEDIR.TAG",
            "Signature: 8a477f59\n",
        )
        .with_file("/r/tools/xtask/target/evade.rs", "fn a() {}\n")
        .answering(
            "/r/target/xtask/source/sgconfig.yml",
            exits(0, &answer.join("\n")),
        );

    let run = run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!("--json=stream -- {} {}", copy(LIB), copy(part))));
    let own: Vec<(&str, &str)> = run
        .out
        .iter()
        .filter(|line| line.starts_with("[source]"))
        .filter_map(|line| line.split_once(": The "))
        .map(|(place, said)| {
            (
                place,
                said.split_once(", and the stage")
                    .map_or(said, |(what, _)| what),
            )
        })
        .collect();
    assert_eq!(
        own,
        [
            (
                "[source] tools/xtask/src/part.rs:1",
                "`path` attribute brings code into the crate from `../target/evade.rs`"
            ),
            (
                "[source] tools/xtask/src/part.rs:3",
                "`include!` brings code into the crate from `../target/evade.rs`"
            ),
        ]
    );
}

/// A file of the member that git ignores is none of the member's, and one
/// that git does not track and does not ignore is.
///
/// Scenario: the change edits a file of the Python member, which also
/// holds a Python file under `python/venv/`, a folder that git lists as
/// ignored, and one under `python/extra/`, which git lists nowhere.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the file under `extra/`,
///   the member's module and its test file: the file under `venv/` is not
///   read.
#[test]
fn a_file_of_the_member_that_git_ignores_is_not_read() {
    let fake = machine("M\0python/src/importa/version.py\0")
        .with_file("/r/python/venv/lib/site.py", "x = 1  # noqa\n")
        .with_file("/r/python/extra/kept.py", "x = 1\n")
        .answering(IGNORED, exits(0, "python/venv/\0"));

    run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!(
        "--json=stream -- {} {} {}",
        copy("python/extra/kept.py"),
        copy("python/src/importa/version.py"),
        copy(PY)
    )));
}

/// A git that does not list what it ignores is a failed tool, and the
/// stage reads nothing of a member whose files it cannot tell.
///
/// Scenario: the change edits a file of the Python member and a Rust file
/// of the tool's crate, and the listing of the ignored paths ends with code
/// 128.
///
/// Expected behavior:
/// - one line of a failed tool names `git`;
/// - ast-grep is not started for the stage, though the crate's file waits
///   to be read: the stage reads nothing once it cannot tell the member's
///   files.
#[test]
fn a_git_that_does_not_list_what_it_ignores_is_the_stage_s_failed_tool() {
    let fake = machine("M\0python/src/importa/version.py\0M\0tools/xtask/src/lib.rs\0").answering(
        IGNORED,
        Answer::Exits(128, String::new(), "fatal: index file corrupt\n".to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert!(
        tool_lines(&run.err)
            .iter()
            .any(|line| line.starts_with("tool `git` failed: ")),
        "{:?}",
        run.err
    );
    assert_eq!(
        fake.lines("/r/target/xtask/source/sgconfig.yml"),
        Vec::<String>::new()
    );
}
