// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a dismissal stands, on a change: directly above its unit, and one
//! that stands anywhere else is a finding of the command's own. One whose
//! unit answers under the floor is a note, and no finding.

use xtask::finding::Exit;

use super::enforcing;
use crate::fake::{Answer, exits, heads};
use crate::semantic::far::{PATH, RULE, Unit, notes, ran, report};

/// What perch answers of a file under the stand-in rule: `units`.
fn answered(units: &[Unit<'_>]) -> Answer {
    let read = u32::try_from(units.len()).unwrap_or(u32::MAX);
    exits(0, &report(PATH, &[("TEST-005.outcomes", read, units)]))
}

/// What says that a dismissal on `line` stands above no unit.
fn above_nothing(line: u32) -> String {
    format!(
        "[semantic] crates/a/src/lib.rs:{line}: The dismissal of `TEST-005.outcomes` stands directly above no unit that the rule is asked of, and dismisses nothing. — fix: Write the line directly above its unit, with nothing between the two but comment lines and attributes, each on one line; or remove it."
    )
}

/// A dismissal inside a body dismisses nothing, the next unit least of all.
///
/// Scenario: a change's file holds two tests with no blank line between
/// them; a dismissal with a reason stands inside the body of the first, on
/// line 5; the first, on line 4, is quiet at 10%, and the second, on line
/// 8, fires at 90%. The run enforces.
///
/// Expected behavior:
/// - the dismissal is the first finding, of `semantic` on line 5, that it
///   stands directly above no unit;
/// - the second test is a finding of the rule on line 8;
/// - nothing is dismissed, and the exit is 1.
#[test]
fn a_dismissal_inside_a_body_dismisses_nothing_the_next_unit_least_of_all() {
    let head = "// The head.\n\n#[test]\nfn first() {\n    // perch: ignore[TEST-005.outcomes] -- stands in the body of first\n}\n#[test]\nfn second() {}\n";
    let far = enforcing(RULE, head).scanning(
        "The head.",
        answered(&[("first", 4, 0.10), ("second", 8, 0.90)]),
    );

    let run = ran("semantic", &far);

    assert_eq!(
        heads(&run.out),
        [
            "[semantic] crates/a/src/lib.rs:5",
            "[TEST-005.outcomes] crates/a/src/lib.rs:8",
        ]
    );
    assert_eq!(run.out[0], above_nothing(5));
    let said = notes(&run);
    assert!(
        said.contains(&"`TEST-005.outcomes`: asked 2, broken 1, dismissed 0, inherited 0."),
        "{said:?}"
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// One dismissal takes one unit: the one directly below it.
///
/// Scenario: a change's file holds three tests in a row with no blank line
/// between them, on lines 4, 6 and 8, under one dismissal with a reason on
/// line 2; each fires at 90%, and the base holds no such test. The run
/// enforces.
///
/// Expected behavior:
/// - the first test is dismissed;
/// - the second and the third are findings of the rule, on lines 6 and 8;
/// - the count is asked 3, broken 2, dismissed 1, inherited 0, and the exit
///   is 1.
#[test]
fn one_dismissal_takes_one_unit_the_one_directly_below_it() {
    let head = "// The head.\n// perch: ignore[TEST-005.outcomes] -- one line for the file\n#[test]\nfn first() {}\n#[test]\nfn second() {}\n#[test]\nfn third() {}\n";
    let far = enforcing(RULE, head).scanning(
        "The head.",
        answered(&[("first", 4, 0.90), ("second", 6, 0.90), ("third", 8, 0.90)]),
    );

    let run = ran("semantic", &far);

    assert_eq!(
        heads(&run.out),
        [
            "[TEST-005.outcomes] crates/a/src/lib.rs:6",
            "[TEST-005.outcomes] crates/a/src/lib.rs:8",
        ]
    );
    let said = notes(&run);
    assert!(
        said.contains(&"`TEST-005.outcomes`: asked 3, broken 2, dismissed 1, inherited 0."),
        "{said:?}"
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// A dismissal that stands above no unit is a finding, and never silent.
///
/// Scenario: the members are two files of a change, each with one test on
/// line 4 or 5. In the first, a dismissal of the rule stands a blank line
/// above the test, on line 2, and the test fires at 90%. In the second, a
/// dismissal of `NO-SUCH`, a rule that no file states, stands above a
/// `struct`, on line 6, and the test is quiet at 10%. The run enforces.
///
/// Expected behavior:
/// - the first prints the dismissal's finding on line 2, that it stands
///   directly above no unit, and the test's own on line 5;
/// - the second prints one finding on line 6, that the dismissal names no
///   rule that the file is put to;
/// - each exits 1.
#[test]
fn a_dismissal_that_stands_above_no_unit_is_a_finding_and_never_silent() {
    let apart = "// The head.\n// perch: ignore[TEST-005.outcomes] -- far above\n\n#[test]\nfn planted() {}\n";
    let stray = "// The head.\n\n#[test]\nfn planted() {}\n\n// perch: ignore[NO-SUCH] -- above no unit at all\nstruct S;\n";

    let first = ran(
        "semantic",
        &enforcing(RULE, apart).scanning("The head.", answered(&[("planted", 5, 0.90)])),
    );
    let second = ran(
        "semantic",
        &enforcing(RULE, stray).scanning("The head.", answered(&[("planted", 4, 0.10)])),
    );

    assert_eq!(
        heads(&first.out),
        [
            "[semantic] crates/a/src/lib.rs:2",
            "[TEST-005.outcomes] crates/a/src/lib.rs:5",
        ]
    );
    assert_eq!(first.out[0], above_nothing(2));
    assert_eq!(
        second.out,
        [
            "[semantic] crates/a/src/lib.rs:6: The dismissal names `NO-SUCH`, which is no rule that the file is put to. — fix: Name a rule of `.perch/rules/` that covers the file, or remove the line."
        ]
    );
    assert_eq!((first.exit, second.exit), (Exit::Findings, Exit::Findings));
}

/// A dismissal of a rule of whole files stands among the lines that open
/// the file.
///
/// Scenario: a rule of files fires at 81% on a change's file, whose
/// dismissal of the rule, with a reason, is its last line, line 4, under a
/// function. The run enforces.
///
/// Expected behavior:
/// - the file's own finding is printed on line 1;
/// - the dismissal is a finding of `semantic` on line 4, that it stands
///   outside the comment lines that open the file;
/// - the exit is 1.
#[test]
fn a_dismissal_of_a_rule_of_whole_files_stands_among_the_lines_that_open_the_file() {
    let rule = "- name: LAYER-API\n  where: \"crates/**/*.rs\"\n  each: file\n  min: 70\n  gate: true\n  ensure: A face adapts and never decides.\n";
    let head = "// The head.\n\nfn first() {}\n// perch: ignore[LAYER-API] -- the one place that orders the leaves\n";
    let far = enforcing(rule, head).scanning(
        "The head.",
        exits(0, &report(PATH, &[("LAYER-API", 1, &[(PATH, 1, 0.81)])])),
    );

    let run = ran("semantic", &far);

    assert_eq!(
        heads(&run.out),
        [
            "[LAYER-API] crates/a/src/lib.rs:1",
            "[semantic] crates/a/src/lib.rs:4",
        ]
    );
    assert_eq!(
        run.out[1],
        "[semantic] crates/a/src/lib.rs:4: The dismissal of `LAYER-API`, a rule of whole files, stands outside the comment lines that open the file, and dismisses nothing. — fix: Move the line among the comment lines that open the file, or remove it."
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// A dismissal of a rule that the far side did not answer is left as it
/// is.
///
/// Scenario: a change's one test has a dismissal with a reason directly
/// above it, and the scan of its file ends with perch's words for a
/// refused connection. The run enforces.
///
/// Expected behavior:
/// - nothing is printed on standard output: the dismissal is not judged;
/// - the exit is 3.
#[test]
fn a_dismissal_of_a_rule_that_the_far_side_did_not_answer_is_left_as_it_is() {
    let head = "// The head.\n\n// perch: ignore[TEST-005.outcomes] -- its list names a guard\n#[test]\nfn planted() {}\n";
    let silent = "perch: nothing could be read: 4 failed; last error: fetch failed\n";
    let far = enforcing(RULE, head).scanning(
        "The head.",
        Answer::Exits(1, String::new(), silent.to_owned()),
    );

    let run = ran("semantic", &far);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Unanswered);
}

/// A dismissal whose unit answers under the floor is a note, and no
/// finding.
///
/// Scenario: the members are two changes, each with a dismissal that gives
/// its reason and stands where one stands, and the run enforces. In the
/// first, the dismissal of the stand-in rule is on line 3, directly above
/// the change's one test, which answers 68%. In the second, a rule of
/// whole files is dismissed on line 2, among the lines that open the file,
/// which answers 20%.
///
/// Expected behavior:
/// - each prints nothing on standard output, and exits 0;
/// - each has one note that the dismissal has nothing to dismiss in this
///   run, with its place, what answered and how much against the floor,
///   and that it is no finding.
#[test]
fn a_dismissal_whose_unit_answers_under_the_floor_is_a_note_and_no_finding() {
    let whole = "- name: LAYER-API\n  where: \"crates/**/*.rs\"\n  each: file\n  min: 70\n  gate: true\n  ensure: A face adapts and never decides.\n";
    let opened = "// The head.\n// perch: ignore[LAYER-API] -- the one place that orders the leaves\n\nfn first() {}\n";
    let above =
        super::marked("// perch: ignore[TEST-005.outcomes] -- its one outcome is asserted below");
    let members = [
        (
            RULE,
            above.as_str(),
            answered(&[("planted", 5, 0.68)]),
            "the dismissal of `TEST-005.outcomes` at `crates/a/src/lib.rs:3` has nothing to dismiss in this run: `planted` answers 68% against a floor of 70%. It is no finding, since an answer moves between two askings.",
        ),
        (
            whole,
            opened,
            exits(0, &report(PATH, &[("LAYER-API", 1, &[(PATH, 1, 0.20)])])),
            "the dismissal of `LAYER-API` at `crates/a/src/lib.rs:2` has nothing to dismiss in this run: this file answers 20% against a floor of 70%. It is no finding, since an answer moves between two askings.",
        ),
    ];
    for (rules, head, answer, said) in members {
        let far = enforcing(rules, head).scanning("The head.", answer);

        let run = ran("semantic", &far);

        assert_eq!(run.out, Vec::<String>::new(), "{said}");
        assert_eq!(run.exit, Exit::Clean, "{said}");
        let idle = |note: &&str| note.contains("has nothing to dismiss in this run");
        let told: Vec<&str> = notes(&run).into_iter().filter(idle).collect();
        assert_eq!(told, [said]);
    }
}

/// A unit that answers on both sides of the floor in two runs is dismissed
/// in one, and noted in the other.
///
/// Scenario: the stand-in rule sees its unit's whole file, so each run
/// asks again. The change's one test has a dismissal with a reason
/// directly above it, and answers 73% in a first run and 68% in a second,
/// on one machine. The run enforces.
///
/// Expected behavior:
/// - neither run prints anything on standard output, and each exits 0;
/// - the first run's note shows the unit as dismissed, with the reason;
/// - the second run's note says that the dismissal has nothing to dismiss
///   in this run, since the test answers 68% against a floor of 70%;
/// - two scans are started, one in each run: nothing was kept between them.
#[test]
fn a_unit_that_answers_on_both_sides_of_the_floor_in_two_runs_is_dismissed_then_noted() {
    let seeing = RULE.replace("  each: test\n", "  each: test\n  sees: file\n");
    let head =
        super::marked("// perch: ignore[TEST-005.outcomes] -- its one outcome is asserted below");
    let far = enforcing(&seeing, &head).scanning_in_turn(
        "The head.",
        vec![
            answered(&[("planted", 5, 0.73)]),
            answered(&[("planted", 5, 0.68)]),
        ],
    );

    let (first, second) = (ran("semantic", &far), ran("semantic", &far));

    for run in [&first, &second] {
        assert_eq!(run.out, Vec::<String>::new());
        assert_eq!(run.exit, Exit::Clean);
    }
    let dismissed = "dismissed, since \"its one outcome is asserted below\": [TEST-005.outcomes] crates/a/src/lib.rs:5: ";
    assert!(
        notes(&first).iter().any(|note| note.starts_with(dismissed)),
        "{:?}",
        notes(&first)
    );
    let idle = "the dismissal of `TEST-005.outcomes` at `crates/a/src/lib.rs:3` has nothing to dismiss in this run: `planted` answers 68% against a floor of 70%. It is no finding, since an answer moves between two askings.";
    assert!(notes(&second).contains(&idle), "{:?}", notes(&second));
    assert_eq!(far.scans(), 2);
}
