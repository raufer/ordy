// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the stage `source` refuses of what a crate reads, and what a change
//! affects meanwhile: a read that no form follows, a read through a link
//! that leads out of the repository, and a target or a build script whose
//! source lies outside its crate's folder. `cases/selection/reads-bound.txt`
//! and `reads-linked.txt` hold the stand-in tree with one file more each.

use super::{TREE, described, nextest, reading, two_crates};
use crate::fake::{Fake, Run, run};

/// The stand-in tree, with a file of the tool that binds the crate's folder
/// to a name at its line 5, names it twice at its line 7, whose doc test
/// reads a file at its line 13, which moves a followed chain in the
/// chain's own statement at its lines 18 to 20, which joins a literal that
/// climbs after a variable at its line 24, whose second doc test takes
/// the folder by an escape and by `concat!` at its lines 30 and 31, and
/// which brings in a file of the build's output folder at its line 36.
const BOUND: &str = include_str!("../../cases/selection/reads-bound.txt");
/// The stand-in tree, with a file of the tool that brings in, at its line
/// 4, a file from the folder `linkdir` beside it.
const LINKED: &str = include_str!("../../cases/selection/reads-linked.txt");

/// The stage's own finding at `place` for the crate's folder taken where
/// no followed form consumes it.
fn folder(place: &str) -> String {
    format!(
        "[source] {place}: The crate's folder is taken here in a form that the reader of what a crate reads cannot follow to what is read, so a change to a file that is read through it would run no test of this crate. — fix: Write the path where the folder is taken, by `join` with literals, in a statement of its own that `let` binds, outside any other macro's arguments: `let path = Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"…\");`. Or embed the file with `include_str!`."
    )
}

/// The stage's own finding at `place` for an including macro that is given
/// what is no literal.
fn included(place: &str) -> String {
    format!(
        "[source] {place}: The macro brings in a file whose path is given here in a form that the reader of what a crate reads cannot follow, so a change to that file would run no test of this crate. — fix: Give the macro one string literal, or `concat!(env!(\"CARGO_MANIFEST_DIR\"), \"…\")` with literals alone after the folder."
    )
}

/// The findings that the stage prints for the file of `BOUND`, sorted.
fn of_the_bound_file() -> Vec<String> {
    let at = |line: u32| format!("tools/xtask/tests/verify/bound.rs:{line}");
    vec![
        doc_test(&at(13)),
        folder(&at(18)),
        folder(&at(19)),
        folder(&at(20)),
        folder(&at(24)),
        doc_test(&at(30)),
        doc_test(&at(31)),
        included(&at(36)),
        folder(&at(5)),
        folder(&at(7)),
    ]
}

/// The stage's own finding at `place` for a doc test that reads.
fn doc_test(place: &str) -> String {
    format!(
        "[source] {place}: This doc test reads a file or takes the crate's folder, and the reader of what a crate reads follows no path in a doc test, so a change to what it reads would run no test of this crate. — fix: Read the file in a test of the crate, and write in the example what it shows."
    )
}

/// The stage's own finding at `place` for a path that leads out of the
/// repository.
fn leads_out(place: &str) -> String {
    format!(
        "[source] {place}: The path that is read here leads out of the repository, or cannot be resolved inside it, so a change to the file that it reads would run no test of this crate. — fix: Read a file of the repository, by a path that leads to it through no link out of the repository."
    )
}

/// The stage's own findings that a run printed, sorted.
fn own(ran: &Run) -> Vec<String> {
    let mut found: Vec<String> = ran
        .out
        .iter()
        .filter(|line| line.starts_with("[source]"))
        .cloned()
        .collect();
    found.sort();
    found
}

/// A read that no form follows runs its crate's tests for every change,
/// and is the stage `source`'s own finding at its line.
///
/// Scenario: the tree holds one file more of the tool: at its line 5 the
/// crate's folder is bound to a name, which the next line joins a path to;
/// at its line 7 the folder is given twice to `Path::new`; at its line 13
/// a doc test brings a file in; and at its lines 18 to 20 a chain that
/// leads to `docs/a.md` is given `with_file_name` in its own statement:
/// after `to_path_buf`, after a bracket, and as a function; and at its
/// line 24 a chain joins `src`, a variable, and then a literal that climbs
/// three folders; and a second doc test takes `env!` of the folder's name
/// spelt with an escape at its line 30, of the name built by `concat!` at
/// its line 31, and of another variable at its line 32; and at its line 36
/// `include_str!` is given `concat!` of `OUT_DIR` and a literal. A document
/// that no
/// crate's source names changes. `verify --tests` runs on one machine, and
/// `verify --fast` on another that is the same.
///
/// Expected behavior:
/// - the tests' stage runs every test of `xtask`, the crate that holds the
///   reads, and its note adds nothing;
/// - ast-grep is started twice for the reading: once with the rule of a
///   doc's lines, for the one file whose doc lines spell a read, and once
///   without it, for the files that hold none;
/// - the lints print exactly ten findings of the stage `source`, the
///   lines below, each in the words of what it is: the folder at lines 5
///   and 7, the line that names it twice once; the doc test at line 13;
///   the folder at each of the three lines whose chain is moved, and at
///   the line whose literal climbs; the doc test at lines 30 and 31, and
///   not at the line that names another variable; and the including macro
///   at line 36; with what to write instead.
#[test]
fn a_read_that_no_form_follows_runs_its_crate_s_tests_and_is_the_stage_s_own_finding() {
    let tests = reading(BOUND, "README.md");
    let lints = reading(BOUND, "README.md");

    let ran = run("verify --tests --base main", &tests);
    let judged = run("verify --fast --base main", &lints);

    assert_eq!(tests.lines("nextest run"), [nextest("-p xtask")]);
    assert_eq!(super::added(&ran), None);
    let asked = tests.lines("/r/target/xtask/reads/sgconfig.yml");
    let (docs, plain): (Vec<&String>, Vec<&String>) = asked
        .iter()
        .partition(|line| line.contains("id: rust-docline"));
    assert_eq!((docs.len(), plain.len()), (1, 1));
    assert!(docs.iter().all(|line| {
        line.ends_with(" -- /r/target/xtask/reads/tools/xtask/tests/verify/bound.rs")
    }));
    assert!(plain.iter().all(|line| !line.contains("bound.rs")));
    assert_eq!(own(&judged), of_the_bound_file());
}

/// Under `--all` the sources are read whatever the change holds, so that a
/// read that no form follows is the stage's finding with nothing changed.
///
/// Scenario: the tree holds the file whose reads no form follows, and
/// nothing is changed against `main`. `verify --fast --all` runs on one
/// machine, and `verify --fast` on another that is the same.
///
/// Expected behavior:
/// - under `--all` the sources are read, and the lints print the stage's
///   ten findings for that file, the lines that a change prints;
/// - without it nothing is read, and nothing is printed.
#[test]
fn under_all_the_sources_are_read_whatever_the_change_holds() {
    let all = reading(BOUND, "README.md").in_git("", "");
    let plain = reading(BOUND, "README.md").in_git("", "");

    let judged = run("verify --fast --all --base main", &all);
    let unjudged = run("verify --fast --base main", &plain);

    assert!(all.ran(super::READING));
    assert_eq!(own(&judged), of_the_bound_file());
    assert!(!plain.ran(super::READING));
    assert_eq!(unjudged.out, Vec::<String>::new());
}

/// A read through a link is a read of where the link leads, and one that
/// leads out of the repository is followed nowhere.
///
/// Scenario: the tree holds one file more of the tool, which brings in
/// `linkdir/l.txt` from beside it. The file `docs/linked/l.txt` changes on
/// a machine where `linkdir` is a link to `docs/linked`, and on one where
/// it is a plain folder. Then a document changes on a machine where the
/// link leads to a folder outside the repository, under the tests and
/// under the lints.
///
/// Expected behavior:
/// - through the link, the change runs every test of `xtask`;
/// - with a plain folder, the changed file is none that a crate reads, and
///   no test runs;
/// - with the link that leads out, any change runs every test of `xtask`,
///   and the lints print the stage's one finding, the line below, at the
///   line of the read, in the words of a path that leads out.
#[test]
fn a_read_through_a_link_is_a_read_of_where_the_link_leads() {
    let link = "/r/tools/xtask/tests/verify/linkdir";
    let through = reading(LINKED, "docs/linked/l.txt").with_link(link, "/r/docs/linked");
    let plain = reading(LINKED, "docs/linked/l.txt");
    let away = |fake: Fake| fake.with_link(link, "/elsewhere/linked");
    let tests = away(reading(LINKED, "README.md"));
    let lints = away(reading(LINKED, "README.md"));

    run("verify --tests --base main", &through);
    run("verify --tests --base main", &plain);
    run("verify --tests --base main", &tests);
    let judged = run("verify --fast --base main", &lints);

    assert_eq!(through.lines("nextest run"), [nextest("-p xtask")]);
    assert!(!plain.ran("nextest run"));
    assert_eq!(tests.lines("nextest run"), [nextest("-p xtask")]);
    assert_eq!(
        own(&judged),
        [leads_out("tools/xtask/tests/verify/linked.rs:4")]
    );
}

/// A target or a build script whose source lies outside its crate's folder
/// is that crate's file, and the stage `source`'s own finding at the
/// manifest.
///
/// Scenario: cargo describes the command line's face with three things to
/// build: a test inside its folder, a test `shared` from
/// `crates/faces/cli/../shared.rs`, as cargo gives the path that the
/// manifest spells, and a build script from `crates/faces/build.rs`; its
/// manifest names the build script at its
/// line 3 and the test's path at its line 7. The shared file changes, under
/// the tests and under the lints; then a file of the tool alone, under the
/// lints.
///
/// Expected behavior:
/// - the change runs every test of `importa-cli`, and of no other crate;
/// - the lints print exactly two findings of the stage `source`, the lines
///   below, at the manifest: the build script at line 3 and the target at
///   line 7, each with where its code comes from;
/// - for the file of the tool, the stage judges the tool alone, and prints
///   no finding at the manifest of the crate that it does not judge.
#[test]
fn a_target_or_a_build_script_outside_its_crate_is_that_crate_s_file_and_the_stage_s_finding() {
    let inside = r#"{"name":"it","kind":["test"]}"#;
    let built = r#"{"name":"it","kind":["test"],"src_path":"/r/crates/faces/cli/tests/it/main.rs"},{"name":"shared","kind":["test"],"src_path":"/r/crates/faces/cli/../shared.rs"},{"name":"build-script-build","kind":["custom-build"],"src_path":"/r/crates/faces/build.rs"}"#;
    let metadata = two_crates().replace(inside, built);
    let manifest = "[package]\nname = \"importa-cli\"\nbuild = \"../build.rs\"\n\n[[test]]\nname = \"shared\"\npath = \"../shared.rs\"\n";
    let machine = || {
        described(TREE, "crates/faces/shared.rs", &metadata)
            .with_file("/r/crates/faces/cli/Cargo.toml", manifest)
    };
    let (tests, lints) = (machine(), machine());
    let other = described(TREE, "tools/xtask/src/lib.rs", &metadata)
        .with_file("/r/crates/faces/cli/Cargo.toml", manifest);
    let enters = |line: u32, what: &str, from: &str| {
        format!(
            "[source] crates/faces/cli/Cargo.toml:{line}: The {what} brings code into the crate from `{from}`, and the stage reads no such file: code enters a crate only from a file that ends in `.rs` inside the crate's folder and outside cargo's own target directory. — fix: Put the source in a file that ends in `.rs` inside the crate's folder, and name that file in the manifest."
        )
    };

    run("verify --tests --base main", &tests);
    let judged = run("verify --fast --base main", &lints);
    let of_the_tool = run("verify --fast --base main", &other);

    assert!(metadata.contains("cli/../shared.rs"));
    assert_eq!(own(&of_the_tool), Vec::<String>::new());
    assert_eq!(tests.lines("nextest run"), [nextest("-p importa-cli")]);
    assert_eq!(
        own(&judged),
        [
            enters(3, "build script", "crates/faces/build.rs"),
            enters(7, "target `shared`", "crates/faces/shared.rs"),
        ]
    );
}
