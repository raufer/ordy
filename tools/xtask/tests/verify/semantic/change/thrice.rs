// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule over a part's language is judged on a changed file by two of
//! three askings: the verdict is taken as soon as two answers agree, and a
//! third is asked only where the first two differ.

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

/// What the note of a file's answers opens with.
const ASKED: &str = "`LANG-001.crates` `crates/a/src/lib.rs` was asked ";

/// The answer of a scan that gives the changed file `sure` under the rule.
fn given(sure: f64) -> Answer {
    exits(
        0,
        &report(PATH, &[("LANG-001.crates", 1, &[(PATH, 1, sure)])]),
    )
}

/// What perch prints last when the far side refuses the connection.
fn silent() -> Answer {
    Answer::Exits(
        1,
        String::new(),
        "perch: nothing could be read: 4 failed; last error: fetch failed\n".to_owned(),
    )
}

/// The machine whose change edits one file under the rule, enforcing, with
/// the scans of the file's text at the head answered by `head` in turn,
/// and by the last of them from then on.
fn answering(head: Vec<Answer>) -> Far {
    Far::changed(SPOKEN, "// The head.\n")
        .later(|fake| {
            fake.with_var("IMPORTA_SEMANTIC", "enforce")
                .with_file("/r/crates/AGENTS.md", HUB)
                .with_file("/r/.perch/rules/cases.toml", OFFENDER)
        })
        .scanning_in_turn("The head.", head)
}

/// The same machine, with each scan of the head's text given one of
/// `head`, in turn.
fn spoken(head: &[f64]) -> Far {
    answering(head.iter().map(|sure| given(*sure)).collect())
}

/// What a run printed on standard output, the note that gives a file's
/// answers, without what opens it, and the run's exit.
fn asked(far: &Far) -> (Vec<String>, Option<String>, Exit) {
    let run = ran("semantic", far);
    let note = notes(&run)
        .into_iter()
        .find_map(|note| note.strip_prefix(ASKED));
    (run.out.clone(), note.map(str::to_owned), run.exit)
}

/// The verdict of a rule over a part's language is taken as soon as two
/// answers agree.
///
/// Scenario: a change edits one file under a rule of whole files that
/// sends a hub and has no labelled case; the rule gates, and the run
/// enforces. The members are the six orders in which the askings of the
/// file's text may answer, past the floor of 70 or under it: 81% and 74%;
/// 12% and 9%; 81%, 12% and 74%; 81%, 12% and 9%; 12%, 81% and 74%; and
/// 12%, 81% and 9%. A further asking would be given the last answer
/// again. The base's text is quiet.
///
/// Expected behavior:
/// - where the first two answers agree, no third is asked: two that fire
///   are a finding, at the lower of the two, 74%, and two that are quiet
///   print nothing;
/// - where the first two differ, a third is asked, and decides: the
///   finding is at the middle answer of the three, 74%, or nothing is
///   printed;
/// - a finding is exit 1, and no finding exit 0;
/// - a member with an answer past the floor has a note that gives each
///   answer in the order asked, and the verdict; the member with none has
///   no such note;
/// - the scans started are those askings and no more, with two of the
///   base's text, which agree, where the head fires.
#[test]
fn the_verdict_of_a_rule_over_a_part_s_language_is_taken_as_soon_as_two_answers_agree() {
    let agree = |verdict: &str| format!("so it {verdict}: the two agree, and no third is asked.");
    let third = |verdict: &str| format!("so it {verdict}, by 2 of the 3.");
    let members: [(&[f64], bool, Option<String>, usize); 6] = [
        (
            &[0.81, 0.74],
            true,
            Some(format!(
                "2 times: 81%, 74% against a floor of 70%, {}",
                agree("fires")
            )),
            4,
        ),
        (&[0.12, 0.09], false, None, 2),
        (
            &[0.81, 0.12, 0.74],
            true,
            Some(format!(
                "3 times: 81%, 12%, 74% against a floor of 70%, {}",
                third("fires")
            )),
            5,
        ),
        (
            &[0.81, 0.12, 0.09],
            false,
            Some(format!(
                "3 times: 81%, 12%, 9% against a floor of 70%, {}",
                third("stays quiet")
            )),
            3,
        ),
        (
            &[0.12, 0.81, 0.74],
            true,
            Some(format!(
                "3 times: 12%, 81%, 74% against a floor of 70%, {}",
                third("fires")
            )),
            5,
        ),
        (
            &[0.12, 0.81, 0.09],
            false,
            Some(format!(
                "3 times: 12%, 81%, 9% against a floor of 70%, {}",
                third("stays quiet")
            )),
            3,
        ),
    ];
    for (answers, fires, said, scans) in members {
        let far = spoken(answers);

        let (found, note, exit) = asked(&far);

        if fires {
            assert_eq!(found.len(), 1, "{answers:?}: {found:?}");
            assert!(
                found[0].starts_with(
                    "[LANG-001.crates] crates/a/src/lib.rs:1: The model is 74% sure that this file breaks the rule, whose floor is 70%: "
                ),
                "{answers:?}: {}",
                found[0]
            );
            assert_eq!(exit, Exit::Findings, "{answers:?}");
        } else {
            assert_eq!((found, exit), (Vec::new(), Exit::Clean), "{answers:?}");
        }
        assert_eq!(note, said, "{answers:?}");
        assert_eq!(far.scans(), scans, "{answers:?}");
    }
}

/// Two answers that fire are a finding, whatever a third would say.
///
/// Scenario: a change's one file answers 81% and then 74% under the rule,
/// and any further scan of its text would end with perch's words for a
/// refused connection. The base's text is quiet.
///
/// Expected behavior:
/// - the finding is printed, and the exit is 1: the far side's silence is
///   never met, since no third is asked.
#[test]
fn two_answers_that_fire_are_a_finding_whatever_a_third_would_say() {
    let far = answering(vec![given(0.81), given(0.74), silent()]);

    let run = ran("semantic", &far);

    assert_eq!(run.out.len(), 1, "{:?}", run.out);
    assert_eq!(run.exit, Exit::Findings);
}

/// Each answer is kept, and a second run asks nothing.
///
/// Scenario: a change's one file is given 81%, 12% and 9% under the rule,
/// and the command is run twice on one machine.
///
/// Expected behavior:
/// - the first run starts three scans, and the second none;
/// - the second run's note gives the same three answers, in their order.
#[test]
fn each_answer_is_kept_and_a_second_run_asks_nothing() {
    let far = spoken(&[0.81, 0.12, 0.09]);

    let first = asked(&far);
    let scans = far.scans();
    let second = asked(&far);

    assert_eq!((scans, far.scans()), (3, 3));
    assert_eq!(first, second);
    assert_eq!(
        second.1.as_deref(),
        Some("3 times: 81%, 12%, 9% against a floor of 70%, so it stays quiet, by 2 of the 3.")
    );
}

/// A unit that fires by two answers at the base too is inherited.
///
/// Scenario: a change's one file is given 81% and 74% under the rule, and
/// the base's text of the file 80% and 75%.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the exit is 0;
/// - a note shows the finding as inherited from `main`;
/// - four scans are started: two of each text.
#[test]
fn a_unit_that_fires_by_two_answers_at_the_base_too_is_inherited() {
    let far = spoken(&[0.81, 0.74]).scanning_in_turn("The base.", vec![given(0.80), given(0.75)]);

    let run = ran("semantic", &far);

    assert_eq!((run.out.len(), run.exit), (0, Exit::Clean));
    let inherited = |note: &&str| {
        note.starts_with("inherited from `main`: [LANG-001.crates] crates/a/src/lib.rs:1: ")
    };
    assert_eq!(notes(&run).into_iter().filter(inherited).count(), 1);
    assert_eq!(far.scans(), 4);
}

/// One answer at the base does not make a unit inherited.
///
/// Scenario: a change's one file is given 81% and 74% under the rule, and
/// the base's text of the file 80%, 10% and 9%: one answer past the floor,
/// of three.
///
/// Expected behavior:
/// - the finding is printed, and the exit is 1: the base is quiet by two
///   of three, so the change brought the unit;
/// - five scans are started: two of the head's text, and three of the
///   base's, whose first two answers differ.
#[test]
fn one_answer_at_the_base_does_not_make_a_unit_inherited() {
    let far = spoken(&[0.81, 0.74])
        .scanning_in_turn("The base.", vec![given(0.80), given(0.10), given(0.09)]);

    let run = ran("semantic", &far);

    assert_eq!((run.out.len(), run.exit), (1, Exit::Findings));
    assert_eq!(far.scans(), 5);
}

/// A rule with a labelled case is asked once.
///
/// Scenario: the same rule has one labelled case, of the changed file, and
/// each scan of the file's text is given 81%. The base's text is quiet.
///
/// Expected behavior:
/// - the one answer fires: a finding at 81%, and exit 1;
/// - no note gives a file's answers;
/// - two scans of the file are started: one of the head's text, and one of
///   the base's.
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

/// Silence before a verdict is decided leaves the rule with no answer.
///
/// Scenario: a change's one file is asked under the rule, and a scan ends
/// with perch's words for a refused connection. The members are two runs:
/// in one the second scan ends so, after a first answer of 81%; in the
/// other the third does, after answers of 81% and 12%, which differ.
///
/// Expected behavior:
/// - each prints nothing on standard output: no two answers agree;
/// - each exits 3: the far side did not answer, and nothing had fired.
#[test]
fn silence_before_a_verdict_is_decided_leaves_the_rule_with_no_answer() {
    let members = [
        vec![given(0.81), silent()],
        vec![given(0.81), given(0.12), silent()],
    ];
    for (member, answers) in members.into_iter().enumerate() {
        let far = answering(answers);

        let run = ran("semantic", &far);

        assert_eq!(run.out, Vec::<String>::new(), "{member}");
        assert_eq!(run.exit, Exit::Unanswered, "{member}");
    }
}
