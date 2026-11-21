// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files of a crate the stage `source` reads, on the fake machine: a
//! `target` that is not cargo's own, a file that several paths lead to, a
//! folder that leads back above itself, and a folder that lies deeper than
//! the stage reads.

use super::stage::{LIB, copy, machine};
use crate::fake::run;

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
