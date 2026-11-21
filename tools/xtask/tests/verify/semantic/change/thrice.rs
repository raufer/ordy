// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule over a part's language is asked of a changed file as it is
//! measured: three times, and judged by two of the three.

use xtask::finding::Exit;

use crate::fake::{Answer, exits};
use crate::semantic::far::{Far, PATH, notes, ran, report};

/// A rule of whole files over the Rust files of `crates/`, which sends the
/// hub at `crates/AGENTS.md` and gates, with a floor of 70.
const SPOKEN: &str = "- name: LANG-001.crates\n  where: \"crates/**/*.rs\"\n  each: file\n  context: crates/AGENTS.md\n  min: 70\n  gate: true\n  ensure: No name of this file says a word that its part never says.\n";

/// A hub of `crates/` that states a language.
const HUB: &str = "The crates.\n\n## Language\n\nOwns: crate.\n";

/// The rule's offender, a text planted where it reaches: the rule has no
/// labelled case, and is asked more than once.
const OFFENDER: &str =
    "[[planted]]\npath = \"crates/a/src/planted.rs\"\ntext = '''\n// Planted.\n'''\n";

/// What the note of a file's three answers opens with.
const ASKED: &str = "`LANG-001.crates` `crates/a/src/lib.rs` was asked 3 times: ";

/// The answer of a scan that gives the changed file `sure` under the rule.
fn given(sure: f64) -> Answer {
    exits(
        0,
        &report(PATH, &[("LANG-001.crates", 1, &[(PATH, 1, sure)])]),
    )
}

/// The machine whose change edits one file under the rule, enforcing, with
/// the scans of the file's text at the head answered by `head` in turn.
fn spoken(head: &[f64]) -> Far {
    Far::changed(SPOKEN, "// The head.\n")
        .later(|fake| {
            fake.with_var("IMPORTA_SEMANTIC", "enforce")
                .with_file("/r/crates/AGENTS.md", HUB)
                .with_file("/r/.perch/rules/cases.toml", OFFENDER)
        })
        .scanning_in_turn("The head.", head.iter().map(|sure| given(*sure)).collect())
}

/// The note of a run that gives a file's three answers, without what opens
/// it.
fn asked(far: &Far) -> (Vec<String>, Option<String>, Exit) {
    let run = ran("semantic", far);
    let note = notes(&run)
        .into_iter()
        .find_map(|note| note.strip_prefix(ASKED));
    (run.out.clone(), note.map(str::to_owned), run.exit)
}

/// A rule over a part's language fires on a changed file by two answers of
/// three.
///
/// Scenario: a change edits one file under a rule of whole files that
/// sends a hub and has no labelled case; the rule gates, and the run
/// enforces. The members are three runs of answers to the file's three
/// scans: 81%, 74% and 12%; 81%, 12% and 9%; and 12%, 9% and 10%. The
/// base's text is quiet.
///
/// Expected behavior:
/// - the first prints one finding at the file, with the middle answer,
///   74%, and exits 1; its note gives the three, and says that it fires;
/// - the second prints nothing and exits 0, though one answer is past the
///   floor; its note gives the three, and says that it stays quiet;
/// - the third prints nothing, exits 0, and has no such note;
/// - each asks the head's text three times; the first asks the base's
///   three times too, six scans in all.
#[test]
fn a_rule_over_a_part_s_language_fires_on_a_changed_file_by_two_answers_of_three() {
    let fires = spoken(&[0.81, 0.74, 0.12]);
    let quiet = spoken(&[0.81, 0.12, 0.09]);
    let silent = spoken(&[0.12, 0.09, 0.10]);

    let (found, said, exit) = asked(&fires);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with(
            "[LANG-001.crates] crates/a/src/lib.rs:1: The model is 74% sure that this file breaks the rule, whose floor is 70%: "
        ),
        "{}",
        found[0]
    );
    assert_eq!(
        said.as_deref(),
        Some("81%, 74%, 12% against a floor of 70%, so it fires, by 2 of the 3.")
    );
    assert_eq!((exit, fires.scans()), (Exit::Findings, 6));
    assert_eq!(
        asked(&quiet),
        (
            Vec::new(),
            Some(
                "81%, 12%, 9% against a floor of 70%, so it stays quiet, by 2 of the 3.".to_owned()
            ),
            Exit::Clean
        )
    );
    assert_eq!(quiet.scans(), 3);
    assert_eq!(asked(&silent), (Vec::new(), None, Exit::Clean));
    assert_eq!(silent.scans(), 3);
}

/// Each of the three answers is kept, and a second run asks nothing.
///
/// Scenario: a change's one file is given 81%, 12% and 9% under the rule,
/// and the command is run twice on one machine.
///
/// Expected behavior:
/// - the first run starts three scans, and the second none;
/// - the second run's note gives the same three answers, in their order.
#[test]
fn each_of_the_three_answers_is_kept_and_a_second_run_asks_nothing() {
    let far = spoken(&[0.81, 0.12, 0.09]);

    let first = asked(&far);
    let scans = far.scans();
    let second = asked(&far);

    assert_eq!((scans, far.scans()), (3, 3));
    assert_eq!(first, second);
    assert_eq!(
        second.1.as_deref(),
        Some("81%, 12%, 9% against a floor of 70%, so it stays quiet, by 2 of the 3.")
    );
}

/// A unit that fires by two of three at the base too is inherited.
///
/// Scenario: a change's one file is given 81%, 74% and 12% under the rule,
/// and the base's text of the file 80%, 75% and 10%.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the exit is 0;
/// - a note shows the finding as inherited from `main`;
/// - six scans are started: three of each text.
#[test]
fn a_unit_that_fires_by_two_of_three_at_the_base_too_is_inherited() {
    let far = spoken(&[0.81, 0.74, 0.12])
        .scanning_in_turn("The base.", vec![given(0.80), given(0.75), given(0.10)]);

    let run = ran("semantic", &far);

    assert_eq!((run.out.len(), run.exit), (0, Exit::Clean));
    let inherited = |note: &&str| {
        note.starts_with("inherited from `main`: [LANG-001.crates] crates/a/src/lib.rs:1: ")
    };
    assert_eq!(notes(&run).into_iter().filter(inherited).count(), 1);
    assert_eq!(far.scans(), 6);
}

/// One answer at the base does not make a unit inherited.
///
/// Scenario: a change's one file is given 81%, 74% and 12% under the rule,
/// and the base's text of the file 80%, 10% and 9%: one answer past the
/// floor, of three.
///
/// Expected behavior:
/// - the finding is printed, and the exit is 1: the base is quiet by two
///   of three, so the change brought the unit.
#[test]
fn one_answer_at_the_base_does_not_make_a_unit_inherited() {
    let far = spoken(&[0.81, 0.74, 0.12])
        .scanning_in_turn("The base.", vec![given(0.80), given(0.10), given(0.09)]);

    let run = ran("semantic", &far);

    assert_eq!((run.out.len(), run.exit), (1, Exit::Findings));
}

/// A rule with a labelled case is asked once.
///
/// Scenario: the same rule has one labelled case, of the changed file, and
/// the file's one scan is given 81%.
///
/// Expected behavior:
/// - the head's text is scanned once, and the one answer fires: a finding
///   at 81%, and exit 1;
/// - no note gives three answers.
#[test]
fn a_rule_with_a_labelled_case_is_asked_once() {
    let case = "[[case]]\nrule = \"LANG-001.crates\"\ntarget = \"crates/a/src/lib.rs\"\nexpect = \"quiet\"\nwhy = \"w\"\n";
    let far = spoken(&[0.81]).later(|fake| fake.with_file("/r/.perch/rules/cases.toml", case));

    let (found, note, exit) = asked(&far);

    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("The model is 81% sure that this file breaks the rule"));
    assert_eq!((note, exit), (None, Exit::Findings));
    assert_eq!(far.fake.lines(" scan crates/a/src/lib.rs ").len(), 2);
}

/// Silence before the three answers are in leaves the rule with no answer.
///
/// Scenario: a change's one file is asked under the rule, and a scan ends
/// with perch's words for a refused connection. The members are two runs:
/// in one the second scan ends so, after a first answer of 81%; in the
/// other the third does, after answers of 81% and 74%.
///
/// Expected behavior:
/// - each prints nothing on standard output: fewer than three answers
///   judge nothing;
/// - each exits 3: the far side did not answer, and nothing had fired.
#[test]
fn silence_before_the_three_answers_are_in_leaves_the_rule_with_no_answer() {
    let silent = Answer::Exits(
        1,
        String::new(),
        "perch: nothing could be read: 4 failed; last error: fetch failed\n".to_owned(),
    );
    let members = [
        vec![given(0.81), silent.clone()],
        vec![given(0.81), given(0.74), silent],
    ];
    for (member, answers) in members.into_iter().enumerate() {
        let far = Far::changed(SPOKEN, "// The head.\n")
            .later(|fake| {
                fake.with_var("IMPORTA_SEMANTIC", "enforce")
                    .with_file("/r/crates/AGENTS.md", HUB)
                    .with_file("/r/.perch/rules/cases.toml", OFFENDER)
            })
            .scanning_in_turn("The head.", answers);

        let run = ran("semantic", &far);

        assert_eq!(run.out, Vec::<String>::new(), "{member}");
        assert_eq!(run.exit, Exit::Unanswered, "{member}");
    }
}
