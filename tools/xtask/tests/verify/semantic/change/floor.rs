// SPDX-License-Identifier: MIT OR Apache-2.0
//! A test that perch does not read is said: where a file's text opens more
//! tests than perch read units, a note names the file with both counts.

use xtask::finding::Exit;

use super::enforcing;
use crate::fake::{Fake, exits};
use crate::semantic::far::{ENDPOINT, Far, HEAD, PATH, RULE, RULES, notes, planted, ran, report};

/// What opens the note, after the file's path.
const UNREAD: &str = " line(s) that open a test, and perch read ";

/// The notes of `far`'s run that say that perch read fewer units than the
/// text opens tests, and the run's exit.
fn unread(far: &Far) -> (Vec<String>, Exit) {
    let run = ran("semantic", far);
    let said = notes(&run).into_iter();
    let found = said.filter(|note| note.contains(UNREAD));
    (found.map(str::to_owned).collect(), run.exit)
}

/// A test that a macro makes is not read, and the run says so.
///
/// Scenario: a change's Rust file holds two lines that open a test: one
/// above a plain function, and one inside the call of a macro, which perch
/// does not read. The scan reads 1 unit under the stand-in rule, of tests,
/// and it is quiet. The run enforces.
///
/// Expected behavior:
/// - one note names the file, the 2 lines that open a test and the 1 unit
///   that perch read under the rule, and says that the rest are judged by
///   no rule and that a test that a macro makes is held by review;
/// - the exit is 0: the note changes no exit.
#[test]
fn a_test_that_a_macro_makes_is_not_read_and_the_run_says_so() {
    let head = "// The head.\n\n#[test]\nfn planted() {}\n\nproptest! {\n    #[test]\n    fn made(x in 0..9) {}\n}\n";
    let far = enforcing(RULE, head).scanning("The head.", planted(0.2));

    let (said, exit) = unread(&far);

    assert_eq!(
        said,
        [
            "`crates/a/src/lib.rs` holds 2 line(s) that open a test, and perch read 1 unit(s) of it under `TEST-005.outcomes`: the rest are judged by no rule. A test that a macro makes is not read, and is held by review."
        ]
    );
    assert_eq!(exit, Exit::Clean);
}

/// A Python test that perch does not read is said too.
///
/// Scenario: a rule of tests covers the Python files; a change's file,
/// `python/tests/test_totals.py`, holds two lines that open a test, a
/// plain one and an `async` one, and the scan reads 1 unit under the rule.
///
/// Expected behavior:
/// - one note names the file with both counts, 2 and 1;
/// - the exit is 0.
#[test]
fn a_python_test_that_perch_does_not_read_is_said_too() {
    let rule = RULE.replace("crates/**/*.rs", "python/**/*.py");
    let path = "python/tests/test_totals.py";
    let head = "# The head.\n\ndef test_one() -> None:\n    assert True\n\n\nasync def test_two() -> None:\n    assert True\n";
    let far = Far::on(
        Fake::clean()
            .with_var("PERCH_BASE_URL", ENDPOINT)
            .in_git(&format!("M\0{path}\0"), "")
            .with_file(RULES, &rule)
            .with_file(&format!("/r/{path}"), head),
    )
    .scanning(
        "The head.",
        exits(
            0,
            &report(path, &[("TEST-005.outcomes", 1, &[("test_one", 3, 0.2)])]),
        ),
    );

    let (said, exit) = unread(&far);

    assert_eq!(
        said,
        [
            "`python/tests/test_totals.py` holds 2 line(s) that open a test, and perch read 1 unit(s) of it under `TEST-005.outcomes`: the rest are judged by no rule. A test that a macro makes is not read, and is held by review."
        ]
    );
    assert_eq!(exit, Exit::Clean);
}

/// Where perch read every test that the text opens, nothing is said.
///
/// Scenario: the members are three changes. Two are under the stand-in
/// rule: a file with one line that opens a test, of which perch read 1
/// unit; and a file with one such line of which perch read 2 units, as for
/// a test that another attribute than `test` gives. The third is under a
/// rule of whole files: a file with two lines that open a test, of which
/// perch read 1 unit, the file itself.
///
/// Expected behavior:
/// - none of the three runs has a note of tests that perch did not read.
#[test]
fn where_perch_read_every_test_that_the_text_opens_nothing_is_said() {
    let two = exits(
        0,
        &report(
            PATH,
            &[(
                "TEST-005.outcomes",
                2,
                &[("planted", 4, 0.2), ("other", 9, 0.2)],
            )],
        ),
    );
    let agree = enforcing(RULE, HEAD).scanning("The head.", planted(0.2));
    let more = enforcing(RULE, HEAD).scanning("The head.", two);
    let whole = "- name: LAYER-API\n  where: \"crates/**/*.rs\"\n  each: file\n  min: 70\n  gate: true\n  ensure: A face adapts and never decides.\n";
    let twice = "// The head.\n\n#[test]\nfn one() {}\n\n#[test]\nfn two() {}\n";
    let of_files = enforcing(whole, twice).scanning(
        "The head.",
        exits(0, &report(PATH, &[("LAYER-API", 1, &[(PATH, 1, 0.2)])])),
    );

    assert_eq!(unread(&agree).0, Vec::<String>::new());
    assert_eq!(unread(&more).0, Vec::<String>::new());
    assert_eq!(unread(&of_files).0, Vec::<String>::new());
}
