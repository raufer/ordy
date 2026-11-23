// SPDX-License-Identifier: MIT OR Apache-2.0
//! The goldens: the text of every answer, in both forms, against the files kept beside this one.
//!
//! `goldens/json/<case>.json` holds the one line and `goldens/human/<case>.txt`
//! the rendering. A golden is written again only on purpose, by running these
//! tests with `GOLDENS=overwrite`, after its change has been read; it is
//! never edited by hand.

use std::ffi::OsStr;
use std::path::PathBuf;

use ordy_cli::{Form, Stream, answer};

/// The specification's page on the output, whose two example lines are goldens.
const PAGE: &str = include_str!("../../../../../docs/spec/output.md");

/// The version of the program in the goldens: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// One case: its name, the words of its line, the value of the variable, the exit that the page gives it, and whether it is a refusal.
type Case = (&'static str, Vec<String>, Option<&'static str>, u8, bool);

/// Returns every case: each kind of answer that the tree gives.
fn cases() -> Vec<Case> {
    let words = |line: &[&str]| {
        line.iter()
            .map(|word| (*word).to_owned())
            .collect::<Vec<_>>()
    };
    vec![
        ("bare", words(&[]), None, 0, false),
        ("tree", words(&["describe"]), None, 0, false),
        ("leaf", words(&["describe", "describe"]), None, 0, false),
        ("help", words(&["describe", "--help"]), None, 0, false),
        ("version", words(&["--version"]), None, 0, false),
        ("unknown-name", words(&["describe", "nope"]), None, 3, true),
        ("unknown-command", words(&["nope"]), None, 2, true),
        (
            "unknown-option",
            words(&["describe", "--nope"]),
            None,
            2,
            true,
        ),
        (
            "invalid-setting",
            words(&["describe"]),
            Some("loud"),
            2,
            true,
        ),
        (
            "escape",
            words(&[
                "describe",
                "\u{1b}]0;title\u{7}\u{1b}[2J\u{202e}x\u{7f}\u{9b}",
            ]),
            None,
            3,
            true,
        ),
        (
            "long-name",
            vec!["describe".to_owned(), "a".repeat(300)],
            None,
            3,
            true,
        ),
    ]
}

/// Returns the golden of `case` in `form`: the line, or the rendering.
fn golden(case: &str, form: Form) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens");
    match form {
        Form::Json => folder.join("json").join(format!("{case}.json")),
        Form::Human => folder.join("human").join(format!("{case}.txt")),
    }
}

/// Every answer is its golden, in the form of the line and in the rendering, with the exit and the stream that the page gives.
///
/// Scenario: each case is answered twice, as it is and with `--human`, and each text is compared with its golden.
///
/// Expected behavior:
/// - the line is the golden under `goldens/json/`, and the rendering the golden under `goldens/human/`, to the byte;
/// - the exit is the one that the page gives the case, in both forms;
/// - the line goes to standard output, and the rendering to standard output for a result and to standard error for a refusal.
#[test]
fn every_answer_is_its_golden_in_both_forms() {
    let tree = crate::profile::program();
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let mut differ = Vec::new();

    for (case, words, setting, exit, refusal) in cases() {
        for form in [Form::Json, Form::Human] {
            let mut line = words.clone();
            if form == Form::Human {
                line.push("--human".to_owned());
            }
            let answered = answer(&tree, &line, setting.map(OsStr::new), AT);
            let stream = if form == Form::Human && refusal {
                Stream::Error
            } else {
                Stream::Output
            };
            assert_eq!(
                (answered.exit(), answered.stream()),
                (exit, stream),
                "{case}"
            );
            let path = golden(case, form);
            if overwrite {
                std::fs::write(&path, answered.text()).unwrap();
            } else if std::fs::read_to_string(&path).ok().as_deref()
                != Some(answered.text().as_str())
            {
                differ.push(path.display().to_string());
            }
        }
    }

    assert!(
        differ.is_empty(),
        "These goldens differ from what the tree answers: {differ:#?}. Read the change, then run with `GOLDENS=overwrite` to write them again."
    );
}

/// The two example lines of the page are the goldens of their cases.
///
/// Scenario: the page's example of a result and its example of a refusal are sought in the goldens of `ordy describe` and of `ordy describe nope`.
///
/// Expected behavior:
/// - the page holds the golden line of `tree`, whole;
/// - the page holds the golden line of `unknown-name`, whole.
#[test]
fn the_two_example_lines_of_the_page_are_the_goldens_of_their_cases() {
    for case in ["tree", "unknown-name"] {
        let line = std::fs::read_to_string(golden(case, Form::Json)).unwrap();

        assert!(line.ends_with('\n'), "{case}");
        assert!(
            PAGE.contains(line.as_str()),
            "the page does not hold the line of `{case}`"
        );
    }
}

/// The bare program returns what `describe` returns.
///
/// Scenario: the goldens of the bare program and of `ordy describe` are compared, in both forms.
///
/// Expected behavior:
/// - the two lines are the same;
/// - the two renderings are the same.
#[test]
fn the_bare_program_returns_what_describe_returns() {
    for form in [Form::Json, Form::Human] {
        let bare = std::fs::read_to_string(golden("bare", form)).unwrap();
        let described = std::fs::read_to_string(golden("tree", form)).unwrap();

        assert_eq!(bare, described);
    }
}
