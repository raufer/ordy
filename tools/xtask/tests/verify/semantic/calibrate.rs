// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask semantic --calibrate`: each rule over its labelled cases,
//! and a rule over a hub's language, which has none.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, exits};
use crate::semantic::far::{ENDPOINT, Far, RULE, RULES, Unit, notes, ran, report};

mod measured;
mod offender;

/// The file of the labelled cases.
const CASES: &str = "/r/.perch/rules/cases.toml";

/// The file that the stand-in cases point into: two tests, `honest` on
/// line 4 and `hollow` on line 7.
const SAMPLE: &str = "// The sample.\n\n#[test]\nfn honest() {}\n\n#[test]\nfn hollow() {}\n";

/// Two cases of the stand-in rule, on lines 1 and 7: `hollow` must fire,
/// and `honest` must stay quiet.
const TWO: &str = "[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"crates/a/src/lib.rs::hollow\"\nexpect = \"fire\"\nwhy = \"its list names an outcome that nothing asserts\"\n\n[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"crates/a/src/lib.rs::honest\"\nexpect = \"quiet\"\nwhy = \"its list and its body agree\"\n";

/// A rule of whole files over `tools/`, which sends the hub at
/// `tools/AGENTS.md`, with a floor of 70.
const HUB_RULE: &str = "- name: LANG-001.tools\n  where: \"tools/**/*.rs\"\n  each: file\n  context: tools/AGENTS.md\n  min: 70\n  gate: false\n  ensure: A name treats no other part's concept as its own.\n";

/// A hub of `tools/` that states a language.
const HUB: &str = "The tool.\n\n## Language\n\nOwns: stage.\n";

/// Where the offender of [`HUB_RULE`] is planted.
const PLANTED: &str = "tools/xtask/src/planted.rs";

/// A file of cases that holds the offender of [`HUB_RULE`] alone, a text
/// planted where the rule reaches, on line 1.
const OFFENDER: &str =
    "[[planted]]\npath = \"tools/xtask/src/planted.rs\"\ntext = '''\n// Planted.\n'''\n";

/// The machine with `rules` in force and `cases` labelled, an endpoint
/// named, and the sample where the stand-in cases point.
fn measuring(rules: &str, cases: &str) -> Far {
    Far::on(
        Fake::clean()
            .with_var("PERCH_BASE_URL", ENDPOINT)
            .in_git("", "")
            .with_file(RULES, rules)
            .with_file(CASES, cases)
            .with_file("/r/crates/a/src/lib.rs", SAMPLE),
    )
}

/// What perch answers of the sample: `honest` and `hollow`, each with its
/// probability.
fn sampled(honest: f64, hollow: f64) -> Answer {
    let units: [Unit<'_>; 2] = [("honest", 4, honest), ("hollow", 7, hollow)];
    exits(
        0,
        &report("crates/a/src/lib.rs", &[("TEST-005.outcomes", 2, &units)]),
    )
}

/// A case that answers as expected is a note with its probability.
///
/// Scenario: the rule has two cases in one file: one test must fire, and
/// is given 86%; the other must stay quiet, and is given 12%.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the exit is 0;
/// - one note for each case gives what was expected, the probability and
///   the floor, and says that it is as expected;
/// - the two cases cost one scan, of their one file.
#[test]
fn a_case_that_answers_as_expected_is_a_note_with_its_probability() {
    let far = measuring(RULE, TWO).scanning("The sample.", sampled(0.12, 0.86));

    let run = ran("semantic --calibrate", &far);

    assert_eq!((run.exit, run.out.len()), (Exit::Clean, 0));
    let notes = notes(&run);
    for expected in [
        "`TEST-005.outcomes` `crates/a/src/lib.rs::hollow`: expected fire, got 86% against a floor of 70%: as expected.",
        "`TEST-005.outcomes` `crates/a/src/lib.rs::honest`: expected stay quiet, got 12% against a floor of 70%: as expected.",
    ] {
        assert!(notes.contains(&expected), "{notes:?}");
    }
    assert_eq!(far.scans(), 1);
}

/// A case that the model answers otherwise is a finding at the case's line,
/// and exit 1 whatever the mode.
///
/// Scenario: the members are the two ways to disagree, each run with the
/// variable unset: the case that must fire is given 40%, and the case
/// that must stay quiet is given 91%.
///
/// Expected behavior:
/// - the first prints one finding under the rule's id at line 1 of the
///   cases' file, the line of the case that must fire, with its
///   probability and the floor;
/// - the second prints one at line 7, the line of the case that must stay
///   quiet;
/// - each exits 1.
#[test]
fn a_case_that_the_model_answers_otherwise_is_a_finding_at_its_line() {
    let fix = "— fix: Reword the rule's `ensure` until the case answers as expected, or correct the case's `expect` and its `why`; the floor is never raised to pass a case, and no case is removed for its answer.";
    let members = [
        (
            sampled(0.12, 0.40),
            format!(
                "[TEST-005.outcomes] .perch/rules/cases.toml:1: The case `crates/a/src/lib.rs::hollow` is expected to fire, and the model is 40% sure that it breaks the rule, whose floor is 70%. {fix}"
            ),
        ),
        (
            sampled(0.91, 0.86),
            format!(
                "[TEST-005.outcomes] .perch/rules/cases.toml:7: The case `crates/a/src/lib.rs::honest` is expected to stay quiet, and the model is 91% sure that it breaks the rule, whose floor is 70%. {fix}"
            ),
        ),
    ];
    for (answer, printed) in members {
        let far = measuring(RULE, TWO).scanning("The sample.", answer);

        let run = ran("semantic --calibrate", &far);

        assert_eq!(run.out, [printed]);
        assert_eq!((run.exit, run.exit.code()), (Exit::Findings, 1));
    }
}

/// A case that cannot be asked, and a rule with no case, are findings of
/// the command's own.
///
/// Scenario: the members are three files of cases for the stand-in rule:
/// one whose one case names `NO-SUCH-RULE`; one whose one case names a
/// test, `absent`, that its file does not hold; and one with no case at
/// all.
///
/// Expected behavior:
/// - the first prints a finding of `semantic` at the case's line, that
///   the case names a rule which `.perch/rules/` does not hold, and one at
///   the rule's line, that the rule has no labelled case;
/// - the second prints one at the case's line, that the case's file opens
///   no function of the name that the target gives;
/// - the third prints one at the rule's line, that the rule has no
///   labelled case;
/// - each exits 1.
#[test]
fn a_case_that_cannot_be_asked_and_a_rule_with_no_case_are_findings() {
    let uncased = "[semantic] .perch/rules/tests.yaml:1: The rule `TEST-005.outcomes` has no labelled case. — fix: Add a case that must fire and exemplars that must stay quiet to `.perch/rules/cases.toml`.";
    let mend =
        "— fix: Correct the case's `rule` or its `target`, so that the rule reads the target.";
    let members = [
        (
            TWO.split("\n\n")
                .next()
                .unwrap()
                .replace("TEST-005.outcomes", "NO-SUCH-RULE"),
            vec![
                format!(
                    "[semantic] .perch/rules/cases.toml:1: The case names the rule `NO-SUCH-RULE`, which `.perch/rules/` does not hold. {mend}"
                ),
                uncased.to_owned(),
            ],
        ),
        (
            TWO.split("\n\n")
                .next()
                .unwrap()
                .replace("::hollow", "::absent"),
            vec![format!(
                "[semantic] .perch/rules/cases.toml:1: The case's target names `absent`, and `crates/a/src/lib.rs` opens no function of that name. {mend}"
            )],
        ),
        (String::new(), vec![uncased.to_owned()]),
    ];
    for (cases, printed) in members {
        let far = measuring(RULE, &cases).scanning("The sample.", sampled(0.12, 0.86));

        let run = ran("semantic --calibrate", &far);

        assert_eq!(run.out, printed, "{cases}");
        assert_eq!(run.exit, Exit::Findings, "{cases}");
    }
}

/// A rule over a hub's language, with no case, is asked three times of
/// each file it covers, and judged two of three.
///
/// Scenario: a rule of whole files sends the hub of `tools/`, which
/// states a language, and has no case. Git tracks three files: two Rust
/// files of `tools/`, and a document that the rule does not cover. The
/// first file is given 81%, 74% and 12% in turn; the second 12%, 74% and
/// 9%. One text is planted where the rule reaches, its offender, and is
/// given 90% each time.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the exit is 0;
/// - nine scans are started: each of the two files and the planted text,
///   three times;
/// - the first file's note gives its three probabilities, and says that
///   it fires;
/// - the second's gives its three, and says that it is quiet;
/// - the planted text's gives its three, and says that it fires.
#[test]
fn a_rule_over_a_hub_s_language_is_asked_three_times_and_judged_two_of_three() {
    let given = |path: &str, sure: f64| {
        exits(
            0,
            &report(path, &[("LANG-001.tools", 1, &[(path, 1, sure)])]),
        )
    };
    let (one, two) = ("tools/xtask/src/one.rs", "tools/xtask/src/two.rs");
    let far = measuring(HUB_RULE, OFFENDER)
        .later(|fake| {
            fake.with_file("/r/tools/AGENTS.md", HUB)
                .with_file(&format!("/r/{one}"), "// One.\n")
                .with_file(&format!("/r/{two}"), "// Two.\n")
                .with_file("/r/tools/README.md", "A document.\n")
                .answering(
                    "git ls-files -z",
                    exits(0, &format!("{one}\0{two}\0tools/README.md\0")),
                )
        })
        .scanning_in_turn(
            "One.",
            vec![given(one, 0.81), given(one, 0.74), given(one, 0.12)],
        )
        .scanning_in_turn(
            "Two.",
            vec![given(two, 0.12), given(two, 0.74), given(two, 0.09)],
        )
        .scanning("Planted.", given(PLANTED, 0.9));

    let run = ran("semantic --calibrate", &far);

    assert_eq!((run.exit, run.out.len()), (Exit::Clean, 0));
    assert_eq!(far.scans(), 9);
    let notes = notes(&run);
    for expected in [
        "`LANG-001.tools` `tools/xtask/src/one.rs`: 81%, 74%, 12% against a floor of 70%: fires.",
        "`LANG-001.tools` `tools/xtask/src/two.rs`: 12%, 74%, 9% against a floor of 70%: quiet.",
        "`LANG-001.tools` `tools/xtask/src/planted.rs`: 90%, 90%, 90% against a floor of 70%: fires.",
    ] {
        assert!(notes.contains(&expected), "{notes:?}");
    }
}

/// A measurement asks afresh, and keeps nothing.
///
/// Scenario: the two labelled cases are measured twice on one machine.
///
/// Expected behavior:
/// - each run starts a scan of the cases' file: two in all;
/// - no answer is written under the target directory's kept answers.
#[test]
fn a_measurement_asks_afresh_and_keeps_nothing() {
    let far = measuring(RULE, TWO).scanning("The sample.", sampled(0.12, 0.86));

    ran("semantic --calibrate", &far);
    ran("semantic --calibrate", &far);

    assert_eq!(far.scans(), 2);
    let kept: Vec<_> = far
        .paths()
        .into_iter()
        .filter(|path| path.starts_with("/r/target/xtask/semantic/answers"))
        .collect();
    assert_eq!(kept, Vec::<std::path::PathBuf>::new());
}

/// A measurement that the far side does not answer is exit 3, and says
/// that it is not whole.
///
/// Scenario: the scan of the cases' file ends at the time limit, with the
/// launcher's exit 124.
///
/// Expected behavior:
/// - the exit is 3;
/// - nothing is printed on standard output;
/// - the last note says that the measurement is not whole.
#[test]
fn a_measurement_that_the_far_side_does_not_answer_is_exit_3() {
    let far = measuring(RULE, TWO).scanning(
        "The sample.",
        Answer::Exits(124, String::new(), String::new()),
    );

    let run = ran("semantic --calibrate", &far);

    assert_eq!((run.exit, run.exit.code()), (Exit::Unanswered, 3));
    assert_eq!(run.out, Vec::<String>::new());
    let last = notes(&run).last().copied().unwrap_or_default();
    assert!(
        last.starts_with("the far side did not answer: the measurement is not whole, and the run ends with exit 3. "),
        "{last}"
    );
}

/// A case whose target is planted is asked of the planted text, wherever
/// the rule's `where` reaches.
///
/// Scenario: the file of the cases plants a text at `planted/hollow.rs`,
/// a path where the tree holds no file and which the rule's `where` does
/// not cover, and labels its one test as a case that must fire; the model
/// gives it 88%.
///
/// Expected behavior:
/// - the view holds the planted text at the planted path;
/// - the case's note says that it fired as expected, at 88%;
/// - nothing is printed on standard output, and the exit is 0.
#[test]
fn a_case_whose_target_is_planted_is_asked_of_the_planted_text() {
    let text = "// The planted.\n#[test]\nfn hollow() {}\n";
    let cases = format!(
        "[[planted]]\npath = \"planted/hollow.rs\"\ntext = '''\n{text}'''\n\n[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"planted/hollow.rs::hollow\"\nexpect = \"fire\"\nwhy = \"its list names an outcome that nothing asserts\"\n"
    );
    let units: [Unit<'_>; 1] = [("hollow", 3, 0.88)];
    let far = measuring(RULE, &cases).scanning(
        "The planted.",
        exits(
            0,
            &report("planted/hollow.rs", &[("TEST-005.outcomes", 1, &units)]),
        ),
    );

    let run = ran("semantic --calibrate", &far);

    assert_eq!(far.wrote("planted/hollow.rs").as_deref(), Some(text));
    let notes = notes(&run);
    assert!(
        notes.contains(&"`TEST-005.outcomes` `planted/hollow.rs::hollow`: expected fire, got 88% against a floor of 70%: as expected."),
        "{notes:?}"
    );
    assert_eq!((run.exit, run.out.len()), (Exit::Clean, 0));
}

/// A measurement asks afresh even of a file whose answer a run has kept.
///
/// Scenario: a change edits the sample file under the stand-in rule with a
/// floor of 90, so that both of its tests are quiet, and a run of the
/// command keeps the rule's answer for the file; the two labelled cases,
/// which are of that same file, are then measured on the same machine.
///
/// Expected behavior:
/// - the change's run starts one scan;
/// - the measurement starts one more, of the same file.
#[test]
fn a_measurement_asks_afresh_even_of_a_file_whose_answer_a_run_has_kept() {
    let far = measuring(RULE, TWO)
        .later(|fake| fake.in_git("M\0crates/a/src/lib.rs\0", ""))
        .scanning("The sample.", sampled(0.12, 0.86));
    let quiet = RULE.replace("min: 70", "min: 90");
    let far = far.later(|fake| fake.with_file(RULES, &quiet));

    ran("semantic", &far);
    let first = far.scans();
    ran("semantic --calibrate", &far);

    assert_eq!(first, 1);
    assert_eq!(far.scans(), 2);
}
