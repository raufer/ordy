// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case that the measurement could not measure is a finding, and never
//! a pass.

use xtask::finding::Exit;

use super::{TWO, measuring, sampled};
use crate::fake::{Answer, Run, exits};
use crate::semantic::far::{RULE, Unit, notes, ran, report};

/// What every finding of a case that cannot be asked tells the reader.
const MEND: &str =
    "— fix: Correct the case's `rule` or its `target`, so that the rule reads the target.";

/// What says that no folder above the sample holds a rule's document.
const NEAREST: &str = "no folder above `crates/a/src/lib.rs`, a tracked file that the rule covers, holds one: the rule is not put to it. — fix: Set the rule's `context` to a path from the root that is a file of the tree, add a file of that name above each such file, or spare them with the rule's `except`.";

/// The first stand-in case, with `from` in it made `to`.
fn case(from: &str, to: &str) -> String {
    let first = TWO.split("\n\n").next().unwrap_or_default();
    format!("{}\n", first.replace(from, to))
}

/// A quiet case whose unit was given no answer is not measured.
///
/// Scenario: a case expects the rule to stay quiet on the test `hollow`,
/// which its file holds, and the scan of the file reads two tests and
/// lists `honest` alone.
///
/// Expected behavior:
/// - one finding of `semantic` is printed at the case's line: the rule
///   gave no answer for the target, so the case is not measured, with how
///   many units perch read and listed;
/// - the exit is 1: a case that was not measured does not pass as quiet.
#[test]
fn a_quiet_case_whose_unit_was_given_no_answer_is_not_measured() {
    let quiet = case("\"fire\"", "\"quiet\"");
    let listed: [Unit<'_>; 1] = [("honest", 4, 0.12)];
    let answered = report("crates/a/src/lib.rs", &[("TEST-005.outcomes", 2, &listed)]);
    let far = measuring(RULE, &quiet).scanning("The sample.", exits(0, &answered));

    let run = ran("semantic --calibrate", &far);

    assert_eq!(
        run.out,
        [format!(
            "[semantic] .perch/rules/cases.toml:1: The rule `TEST-005.outcomes` gave no answer for `crates/a/src/lib.rs::hollow`, so the case is not measured: perch read 2 unit(s) of `crates/a/src/lib.rs`, and listed 1. {MEND}"
        )]
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// A case whose target does not fit its rule is a finding.
///
/// Scenario: the members are two cases. The first, of the stand-in rule,
/// which is asked of each test, names a file and no unit. The second, of a
/// rule of whole files, names a unit in the file. Each file is scanned and
/// answered.
///
/// Expected behavior:
/// - the first prints one finding at the case's line, that the target
///   names no unit and the rule is asked of each test;
/// - the second prints one, that the target names a unit and the rule is
///   asked of whole files;
/// - each exits 1.
#[test]
fn a_case_whose_target_does_not_fit_its_rule_is_a_finding() {
    let whole = "- name: LAYER-API\n  each: file\n  min: 70\n  gate: false\n  ensure: A face adapts and never decides.\n";
    let of_a_file = exits(
        0,
        &report(
            "crates/a/src/lib.rs",
            &[("LAYER-API", 1, &[("crates/a/src/lib.rs", 1, 0.2)])],
        ),
    );
    let no_unit =
        measuring(RULE, &case("::hollow", "")).scanning("The sample.", sampled(0.12, 0.86));
    let a_unit = measuring(whole, &case("TEST-005.outcomes", "LAYER-API"))
        .scanning("The sample.", of_a_file);

    let (first, second) = (
        ran("semantic --calibrate", &no_unit),
        ran("semantic --calibrate", &a_unit),
    );

    assert_eq!(
        first.out,
        [format!(
            "[semantic] .perch/rules/cases.toml:1: The case's target names no unit, and the rule `TEST-005.outcomes` is asked of each test: the target is `<file>::<unit>`. {MEND}"
        )]
    );
    assert_eq!(
        second.out,
        [format!(
            "[semantic] .perch/rules/cases.toml:1: The case's target names a unit, and the rule `LAYER-API` is asked of whole files. {MEND}"
        )]
    );
    assert_eq!((first.exit, second.exit), (Exit::Findings, Exit::Findings));
}

/// A case of a rule that cannot be put to its target is a finding.
///
/// Scenario: two rules of tests have a case each on the same file: the
/// stand-in rule, and `DOC-RULE`, which sends the nearest `NOTES.md`, of
/// which no folder above the file holds one. The file is scanned under the
/// stand-in rule, and its test answers as its case expects.
///
/// Expected behavior:
/// - a finding of `semantic` is printed at the line of the case of
///   `DOC-RULE`, line 7: the rule has no document for the file, so the case
///   cannot be asked;
/// - a second is printed at the line of that rule's `context`, line 11 of
///   the rule file: no folder above the file, which the rule covers, holds
///   a `NOTES.md`;
/// - the exit is 1: the case is not dropped in silence.
#[test]
fn a_case_of_a_rule_that_cannot_be_put_to_its_target_is_a_finding() {
    let documented = RULE
        .replace("TEST-005.outcomes", "DOC-RULE")
        .replace("  each: test\n", "  each: test\n  context: NOTES.md\n");
    let cases = format!(
        "{}\n{}",
        case("", ""),
        case("TEST-005.outcomes", "DOC-RULE")
    );
    let far = measuring(&format!("{RULE}{documented}"), &cases)
        .scanning("The sample.", sampled(0.12, 0.86));

    let run = ran("semantic --calibrate", &far);

    assert_eq!(
        run.out,
        [
            format!(
                "[semantic] .perch/rules/cases.toml:7: The rule `DOC-RULE` has no document for `crates/a/src/lib.rs`, so the case cannot be asked. {MEND}"
            ),
            format!(
                "[semantic] .perch/rules/tests.yaml:11: The rule `DOC-RULE` sends the nearest `NOTES.md` with each unit, and {NEAREST}"
            ),
        ]
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// A case whose file is a link is a finding, and the link is never read
/// through.
///
/// Scenario: a case of the stand-in rule names a test in a file that is a
/// symbolic link on the machine, and that would read were the link
/// followed.
///
/// Expected behavior:
/// - one finding of `semantic` is printed at the case's line, that the
///   case's file is a link, which is never read through;
/// - no scan is started, and the exit is 1.
#[test]
fn a_case_whose_file_is_a_link_is_a_finding_and_the_link_is_never_read_through() {
    let far = measuring(RULE, &case("", ""))
        .later(|fake| fake.linking("/r/crates/a/src/lib.rs"))
        .scanning("The sample.", sampled(0.12, 0.86));

    let run = ran("semantic --calibrate", &far);

    assert_eq!(
        run.out,
        [format!(
            "[semantic] .perch/rules/cases.toml:1: The case's file, `crates/a/src/lib.rs`, is a link, and a link is never read through. {MEND}"
        )]
    );
    assert_eq!(far.scans(), 0);
    assert_eq!(run.exit, Exit::Findings);
}

/// The measurement's note states exit 3 only where the run gives it.
///
/// Scenario: the scan of the cases' file ends with perch's words for a
/// refused connection. The members are two files of cases: the two
/// stand-in cases alone; and the two beside a third, which names a rule
/// that no file states, a finding of the measurement.
///
/// Expected behavior:
/// - the first exits 3, and its note says that the measurement is not
///   whole, and that the run ends with exit 3;
/// - the second exits 1, and its note says that the measurement is not
///   whole, and names no exit.
#[test]
fn the_measurement_s_note_states_exit_3_only_where_the_run_gives_it() {
    let silent = || {
        let said = "perch: nothing could be read: 4 failed; last error: fetch failed\n";
        Answer::Exits(1, String::new(), said.to_owned())
    };
    let with_fault = format!("{TWO}\n{}", case("TEST-005.outcomes", "NO-SUCH-RULE"));
    let unanswered = |run: &Run| -> Vec<String> {
        let said = notes(run).into_iter();
        said.filter(|note| note.starts_with("the far side did not answer"))
            .map(str::to_owned)
            .collect()
    };
    let said = "perch said of `crates/a/src/lib.rs`: perch: nothing could be read: 4 failed; last error: fetch failed";

    let alone = ran(
        "semantic --calibrate",
        &measuring(RULE, TWO).scanning("The sample.", silent()),
    );
    let beside = ran(
        "semantic --calibrate",
        &measuring(RULE, &with_fault).scanning("The sample.", silent()),
    );

    assert_eq!(alone.exit, Exit::Unanswered);
    assert_eq!(
        unanswered(&alone),
        [format!(
            "the far side did not answer: the measurement is not whole, and the run ends with exit 3. {said}"
        )]
    );
    assert_eq!(beside.exit, Exit::Findings);
    assert_eq!(
        unanswered(&beside),
        [format!(
            "the far side did not answer: the measurement is not whole. {said}"
        )]
    );
}

/// A planted text whose path leaves the tree is a finding, and is written
/// nowhere.
///
/// Scenario: the members are four paths of a planted text, each with a
/// case whose target is a test at that path: one that climbs out of the
/// tree, one from the machine's root, one inside git's own folder, and one
/// under `.perch/rules/`.
///
/// Expected behavior:
/// - each prints a finding of `semantic` at the planted text's line, line
///   1, and one at the case's line, line 5, each naming the path;
/// - each exits 1;
/// - no scan is started, and the tool writes nothing.
#[test]
fn a_planted_text_whose_path_leaves_the_tree_is_a_finding_and_is_written_nowhere() {
    for path in [
        "../outside.rs",
        "/r/outside.rs",
        ".git/hooks/pre-commit",
        ".perch/rules/planted.yaml",
    ] {
        let cases = format!(
            "[[planted]]\npath = \"{path}\"\ntext = \"// The planted.\"\n\n[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"{path}::hollow\"\nexpect = \"fire\"\nwhy = \"a case\"\n"
        );
        let far = measuring(RULE, &cases);

        let run = ran("semantic --calibrate", &far);

        let of_the_cases: Vec<&str> = run
            .out
            .iter()
            .filter_map(|line| line.strip_prefix("[semantic] .perch/rules/cases.toml:"))
            .filter_map(|line| {
                line.split_once(" which is not a path")
                    .map(|(head, _)| head)
            })
            .collect();
        assert_eq!(
            of_the_cases,
            [
                format!("1: A planted text states `path` as `{path}`,"),
                format!("5: A case states the file of its `target` as `{path}`,"),
            ],
            "{path}: {:?}",
            run.out
        );
        assert_eq!(run.exit, Exit::Findings, "{path}");
        assert_eq!(far.scans(), 0, "{path}");
        assert_eq!(far.paths(), Vec::<std::path::PathBuf>::new(), "{path}");
    }
}

/// A case whose rule has no document for its file cannot be asked, and is
/// a finding.
///
/// Scenario: the stand-in rule sends the nearest `NOTES.md`, and no folder
/// above the file of its one case holds a file of that name.
///
/// Expected behavior:
/// - a finding of `semantic` is printed at the case's line, that the rule
///   has no document for the file, so the case cannot be asked;
/// - a second is printed at the line of the rule's `context`, line 4 of
///   the rule file, that no folder above the file holds a `NOTES.md`;
/// - no scan is started, and the exit is 1.
#[test]
fn a_case_whose_rule_has_no_document_for_its_file_is_a_finding() {
    let noted = RULE.replace("  each: test\n", "  each: test\n  context: NOTES.md\n");
    let far = measuring(&noted, &case("", "")).scanning("The sample.", sampled(0.12, 0.86));

    let run = ran("semantic --calibrate", &far);

    assert_eq!(
        run.out,
        [
            format!(
                "[semantic] .perch/rules/cases.toml:1: The rule `TEST-005.outcomes` has no document for `crates/a/src/lib.rs`, so the case cannot be asked. {MEND}"
            ),
            format!(
                "[semantic] .perch/rules/tests.yaml:4: The rule `TEST-005.outcomes` sends the nearest `NOTES.md` with each unit, and {NEAREST}"
            ),
        ]
    );
    assert_eq!(far.scans(), 0);
    assert_eq!(run.exit, Exit::Findings);
}
