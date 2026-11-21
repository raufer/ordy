// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which answers a second run finds: an answer is kept by everything that
//! decides it, and asked again when any of that changes.

use std::path::PathBuf;

use xtask::finding::Exit;
use xtask::system::System;

use crate::fake::perch::PERCH;
use crate::fake::{Answer, Fake, metadata};
use crate::semantic::far::{FINDING, Far, HEAD, PATH, RULE, RULES, notes, planted, ran};

/// One change to the machine between two runs.
type Change = fn(Fake) -> Fake;

/// The entries of the kept answers that the tool wrote.
fn entries(far: &Far) -> Vec<PathBuf> {
    far.paths()
        .into_iter()
        .filter(|path| path.starts_with("/r/target/xtask/semantic/answers"))
        .collect()
}

/// A second run of an unchanged change asks nothing.
///
/// Scenario: a change's one test fires at 86%, its base is quiet, and the
/// run reports; the same command is then run again on the machine as the
/// first run left it.
///
/// Expected behavior:
/// - the first run starts two scans, the head's and the base's, and keeps
///   two answers under the target directory;
/// - the second run starts none;
/// - the second prints the same finding;
/// - its notes say that the head's answer and the base's were kept.
#[test]
fn a_second_run_of_an_unchanged_change_asks_nothing() {
    let far = Far::changed(RULE, HEAD).scanning("The head.", planted(0.86));

    let first = ran("semantic", &far);
    let (scans, kept) = (far.scans(), entries(&far).len());
    let second = ran("semantic", &far);

    assert_eq!((scans, kept), (2, 2));
    assert_eq!(far.scans(), 2);
    assert_eq!(
        (first.out, &second.out),
        (vec![FINDING.to_owned()], &vec![FINDING.to_owned()])
    );
    let notes = notes(&second);
    assert!(
        notes.contains(&"perch answered 0 scan(s), with 0 request(s) for $0.000000; 1 answer(s) were kept from an earlier run."),
        "{notes:?}"
    );
    assert!(
        notes.contains(&"at the base, perch answered 0 scan(s), with 0 request(s) for $0.000000; 1 answer(s) were kept from an earlier run."),
        "{notes:?}"
    );
}

/// Each thing that decides an answer, once changed, asks again.
///
/// Scenario: a change's one test is quiet, so that each run asks the head
/// alone. After a first run, the members each change one thing and run
/// again: the file's text, the rule's sentence, the rule's document, the
/// endpoint, the model, and the lock that perch is installed from.
///
/// Expected behavior:
/// - the first run of each member starts one scan;
/// - the run after each change starts one more.
#[test]
fn each_thing_that_decides_an_answer_once_changed_asks_again() {
    let document = RULE.replace("  each: test\n", "  each: test\n  context: AGENTS.md\n");
    let members: [(&str, Change); 6] = [
        ("the file's text", |fake| {
            fake.with_file(&format!("/r/{PATH}"), "// The head, edited.\n")
        }),
        ("the rule's sentence", |fake| {
            let rule = RULE.replace("  each: test\n", "  each: test\n  context: AGENTS.md\n");
            fake.with_file(RULES, &rule.replace("is asserted", "is checked"))
        }),
        ("the rule's document", |fake| {
            fake.with_file("/r/crates/AGENTS.md", "The crates, edited.\n")
        }),
        ("the endpoint", |fake| {
            fake.with_var("PERCH_BASE_URL", "https://other.example/systemone")
        }),
        ("the model", |fake| fake.with_var("PERCH_MODEL_ID", "jev-2")),
        ("the lock", |fake| {
            fake.with_file(PERCH[1].0, &format!("{}\n", PERCH[1].1))
        }),
    ];
    for (what, change) in members {
        let far = Far::changed(&document, HEAD)
            .later(|fake| fake.with_file("/r/crates/AGENTS.md", "The crates.\n"));

        ran("semantic", &far);
        let first = far.scans();
        let far = far.later(change);
        ran("semantic", &far);

        assert_eq!(first, 1, "{what}");
        assert_eq!(far.scans(), 2, "{what}");
    }
}

/// A changed floor asks nothing, and is applied to the kept probability.
///
/// Scenario: a change's one test is given 75% under a floor of 70, and
/// fires; the rule's floor is then raised to 80, and the command is run
/// again, enforcing both times.
///
/// Expected behavior:
/// - the first run prints one finding and exits 1;
/// - the second starts no scan of the head: the only scans are the first
///   run's two;
/// - the second prints nothing and exits 0.
#[test]
fn a_changed_floor_asks_nothing_and_is_applied_to_the_kept_probability() {
    let far = Far::changed(RULE, HEAD)
        .later(|fake| fake.with_var("IMPORTA_SEMANTIC", "enforce"))
        .scanning("The head.", planted(0.75));

    let first = ran("semantic", &far);
    let far = far.later(|fake| fake.with_file(RULES, &RULE.replace("min: 70", "min: 80")));
    let second = ran("semantic", &far);

    assert_eq!((first.out.len(), first.exit), (1, Exit::Findings));
    assert_eq!(far.scans(), 2);
    assert_eq!((second.out.len(), second.exit), (0, Exit::Clean));
}

/// A rule that sees its unit's whole file is asked again each time.
///
/// Scenario: the stand-in rule states `sees: file`; a change's one test is
/// quiet, and the command is run twice.
///
/// Expected behavior:
/// - each run starts one scan;
/// - nothing is kept under the target directory.
#[test]
fn a_rule_that_sees_its_unit_s_whole_file_is_asked_again_each_time() {
    let sees = RULE.replace("  each: test\n", "  each: test\n  sees: file\n");
    let far = Far::changed(&sees, HEAD);

    ran("semantic", &far);
    let first = far.scans();
    ran("semantic", &far);

    assert_eq!((first, far.scans()), (1, 2));
    assert_eq!(entries(&far), Vec::<PathBuf>::new());
}

/// A kept entry that does not read is no entry: the file is asked again.
///
/// Scenario: a change's one test is quiet; after a first run, the one
/// entry that it kept is overwritten with half a document, and the
/// command is run again.
///
/// Expected behavior:
/// - the first run keeps one entry;
/// - the second run starts one more scan, and exits 0.
#[test]
fn a_kept_entry_that_does_not_read_is_no_entry() {
    let far = Far::changed(RULE, HEAD);

    ran("semantic", &far);
    let kept = entries(&far);
    assert_eq!(kept.len(), 1);
    far.write(&kept[0], "{\"read\": 1, \"answers\": [").unwrap();
    let second = ran("semantic", &far);

    assert_eq!(far.scans(), 2);
    assert_eq!(second.exit, Exit::Clean);
}

/// What the far side did not answer is not kept.
///
/// Scenario: the scan of a change's one file ends at the time limit, with
/// the launcher's exit 124; the command is then run again, and the scan
/// answers that the test is quiet.
///
/// Expected behavior:
/// - the first run exits 3, and keeps nothing;
/// - the second run starts a scan of its own, and exits 0.
#[test]
fn what_the_far_side_did_not_answer_is_not_kept() {
    let far = Far::changed(RULE, HEAD).scanning_in_turn(
        "The head.",
        vec![
            Answer::Exits(124, String::new(), String::new()),
            planted(0.10),
        ],
    );

    let first = ran("semantic", &far);
    let kept = entries(&far).len();
    let second = ran("semantic", &far);

    assert_eq!((first.exit, kept), (Exit::Unanswered, 0));
    assert_eq!((far.scans(), second.exit), (2, Exit::Clean));
}

/// An answer kept under one pin is asked again under another.
///
/// Scenario: a change's one test is quiet, and a first run keeps its
/// answer with perch pinned and installed at 0.5.2. The pin then moves to
/// 0.5.3, with the three files of the lock as they were, and the install
/// holds perch at 0.5.3; the command is run again.
///
/// Expected behavior:
/// - the first run starts one scan;
/// - the second starts one more: the answer of the other pin is not
///   recalled.
#[test]
fn an_answer_kept_under_one_pin_is_asked_again_under_another() {
    let far = Far::changed(RULE, HEAD);

    ran("semantic", &far);
    let first = far.scans();
    let moved = metadata("0.13.6").replace("\"perch\":\"0.5.2\"", "\"perch\":\"0.5.3\"");
    let far = far
        .later(|fake| fake.answering("cargo metadata", Answer::Exits(0, moved, String::new())))
        .installing("0.5.3");
    let second = ran("semantic", &far);

    assert_eq!(first, 1);
    assert_eq!(second.exit, Exit::Clean);
    assert_eq!(far.scans(), 2);
}

/// An answer kept for one file is not recalled for another of the same
/// text.
///
/// Scenario: a change's one test is quiet, and a first run keeps its
/// answer. The change then edits a second file too, `crates/a/src/other.rs`,
/// whose text is the first file's, byte for byte; the command is run again.
///
/// Expected behavior:
/// - the first run starts one scan;
/// - the second starts one more, of the second file: the first file's
///   answer is recalled, and is not taken for the second's.
#[test]
fn an_answer_kept_for_one_file_is_not_recalled_for_another_of_the_same_text() {
    let far = Far::changed(RULE, HEAD);

    ran("semantic", &far);
    let first = far.scans();
    let far = far.later(|fake| {
        fake.in_git(&format!("M\0{PATH}\0M\0crates/a/src/other.rs\0"), "")
            .with_file("/r/crates/a/src/other.rs", HEAD)
    });
    ran("semantic", &far);

    assert_eq!(first, 1);
    assert_eq!(far.scans(), 2);
    assert_eq!(far.fake.lines(" scan crates/a/src/other.rs ").len(), 1);
}
