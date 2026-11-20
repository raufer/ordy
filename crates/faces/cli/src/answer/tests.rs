// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answer to a line: its form, its stream, its exit, `--help`, and the setting that is not understood.

use formats::{Outcome, Reason};

use crate::{Answered, Form, Stream, answer, tree};

/// Returns the answer of the program's tree to `line`, split at each space, under `setting`.
fn answered(line: &str, setting: Option<&str>) -> Answered {
    let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
    answer(&tree(), &words, setting)
}

/// Returns the reason of `answered`, when it is a refusal of a reason that the registry holds.
fn reason(answered: &Answered) -> Option<Reason> {
    match answered.output().outcome() {
        Outcome::Refusal { refusal, .. } => refusal.known(),
        Outcome::Result { .. } => None,
    }
}

/// The one line is the form of every answer unless a person asks for the rendering, and it goes to standard output.
///
/// Scenario: `describe`, `describe nope` and `nope` are answered with no option and no setting.
///
/// Expected behavior:
/// - each answer has the form of the line, and its text is the output's line and one line feed;
/// - each goes to standard output, the refusals too;
/// - the exits are `0`, `3` and `2`.
#[test]
fn the_one_line_is_the_form_of_every_answer_and_goes_to_standard_output() {
    let exits: Vec<u8> = ["describe", "describe nope", "nope"]
        .iter()
        .map(|line| {
            let answered = answered(line, None);
            assert_eq!(answered.form(), Form::Json, "{line}");
            assert_eq!(answered.stream(), Stream::Output, "{line}");
            assert_eq!(answered.text(), format!("{}\n", answered.output().line()));
            answered.exit()
        })
        .collect();

    assert_eq!(exits, [0, 3, 2]);
}

/// A person asks for the rendering with the option or with the variable, and the option wins.
///
/// Scenario: `describe` is answered under each pair of the option, given or not, and the variable: unset, empty, `json` and `human`.
///
/// Expected behavior:
/// - with no option, the unset variable, the empty one and `json` give the line, and `human` the rendering;
/// - with `--human`, every one of them gives the rendering, `json` too;
/// - the output is the same in every case.
#[test]
fn a_person_asks_for_the_rendering_with_the_option_or_the_variable_and_the_option_wins() {
    let form = |line: &str, setting: Option<&str>| answered(line, setting).form();

    assert_eq!(form("describe", None), Form::Json);
    assert_eq!(form("describe", Some("")), Form::Json);
    assert_eq!(form("describe", Some("json")), Form::Json);
    assert_eq!(form("describe", Some("human")), Form::Human);
    for setting in [None, Some(""), Some("json"), Some("human")] {
        assert_eq!(form("describe --human", setting), Form::Human);
        assert_eq!(
            answered("describe --human", setting).output(),
            answered("describe", None).output()
        );
    }
}

/// The rendering of a result goes to standard output, that of a refusal to standard error, and the exit is the line's.
///
/// Scenario: `describe --human` and `describe nope --human` are answered.
///
/// Expected behavior:
/// - the result's rendering goes to standard output and exits `0`;
/// - the refusal's rendering goes to standard error and exits `3`, as its line does;
/// - each text is the rendering of the output, and no JSON line.
#[test]
fn the_rendering_of_a_refusal_goes_to_standard_error_and_the_exit_is_the_line_s() {
    let result = answered("describe --human", None);
    let refusal = answered("describe nope --human", None);

    assert_eq!((result.stream(), result.exit()), (Stream::Output, 0));
    assert_eq!((refusal.stream(), refusal.exit()), (Stream::Error, 3));
    assert!(result.text().starts_with("format_version: 1\nok: true\n"));
    assert!(refusal.text().starts_with("format_version: 1\nok: false\n"));
}

/// A value of the variable that is not understood is refused `invalid_setting`, with the option or without it.
///
/// Scenario: `describe describe` is answered under `IMPORTA_OUTPUT=loud`, with `--human` and without it.
///
/// Expected behavior:
/// - both are refused `invalid_setting` and exit `2`, the leaf does not run, and the line is exactly the one below: the arguments that the leaf read, the three declared keys, and no next action;
/// - without the option the answer is the line, and with it the rendering.
#[test]
fn a_value_of_the_variable_that_is_not_understood_is_refused_invalid_setting() {
    let plain = answered("describe describe", Some("loud"));
    let human = answered("describe describe --human", Some("loud"));

    assert_eq!(
        plain.output().line(),
        r#"{"format_version":1,"ok":false,"command":"importa describe","args":{"name":"describe"},"error":{"code":"usage","reason":"invalid_setting","message":"A setting's value is not one that the setting takes.","details":{"setting":"IMPORTA_OUTPUT","value":"loud","expected":"`json` or `human`"}},"fix":"Set the setting to one of the values that `expected` gives, or unset it.","next_actions":[]}"#
    );
    assert_eq!(human.output(), plain.output());
    assert_eq!((plain.form(), plain.exit()), (Form::Json, 2));
    assert_eq!((human.form(), human.stream()), (Form::Human, Stream::Error));
}

/// A setting that is not understood is refused before the leaf's own refusal.
///
/// Scenario: `describe nope`, which the leaf would refuse `unknown_name`, is answered under `IMPORTA_OUTPUT=loud`.
///
/// Expected behavior:
/// - the line is exactly the one below: the refusal `invalid_setting`, with the arguments that the leaf read and no next action;
/// - the exit is `2`, the class of `usage`, and not the `3` of `unknown_name`.
#[test]
fn a_setting_that_is_not_understood_is_refused_before_the_leaf_s_own_refusal() {
    let both = answered("describe nope", Some("loud"));

    assert_eq!(
        both.output().line(),
        r#"{"format_version":1,"ok":false,"command":"importa describe","args":{"name":"nope"},"error":{"code":"usage","reason":"invalid_setting","message":"A setting's value is not one that the setting takes.","details":{"setting":"IMPORTA_OUTPUT","value":"loud","expected":"`json` or `human`"}},"fix":"Set the setting to one of the values that `expected` gives, or unset it.","next_actions":[]}"#
    );
    assert_eq!(both.exit(), 2);
}

/// A long value of the variable is carried cut.
///
/// Scenario: `describe` is answered under a value of `IMPORTA_OUTPUT` that holds 300 characters.
///
/// Expected behavior:
/// - the refusal is `invalid_setting`;
/// - `details.value` holds the first 128 characters of the value and `…`.
#[test]
fn a_long_value_of_the_variable_is_carried_cut() {
    let long = "v".repeat(300);

    let refused = answered("describe", Some(&long));

    let Outcome::Refusal { refusal, .. } = refused.output().outcome() else {
        panic!("a value that is not understood is refused");
    };
    assert_eq!(refusal.known(), Some(Reason::InvalidSetting));
    assert_eq!(
        refusal.details()["value"],
        format!("{}…", "v".repeat(128)).as_str()
    );
}

/// A line that the reader refuses is refused for the line first, whatever the variable holds.
///
/// Scenario: `nope` and `describe --nope` are answered under `IMPORTA_OUTPUT=loud`, and `nope` under `IMPORTA_OUTPUT=human`.
///
/// Expected behavior:
/// - under `loud` the refusals are `unknown_command` and `unknown_option`, never `invalid_setting`, and each is answered with the line;
/// - under `human` the refusal of `nope` is rendered.
#[test]
fn a_line_that_the_reader_refuses_is_refused_for_the_line_first() {
    let command = answered("nope", Some("loud"));
    let option = answered("describe --nope", Some("loud"));

    assert_eq!(reason(&command), Some(Reason::UnknownCommand));
    assert_eq!(reason(&option), Some(Reason::UnknownOption));
    assert_eq!((command.form(), option.form()), (Form::Json, Form::Json));
    assert_eq!(answered("nope", Some("human")).form(), Form::Human);
}

/// `--help` returns the description of the command that the line names, and does not run it.
///
/// Scenario: `describe --help`, `describe nope --help` and `--help` are answered.
///
/// Expected behavior:
/// - `describe --help` is the answer to `describe describe`, to the byte;
/// - `describe nope --help` is that answer too: the leaf did not run, so `nope` is not refused;
/// - `--help` alone is the answer to `describe`: the tree.
#[test]
fn help_returns_the_description_of_the_command_that_the_line_names_and_does_not_run_it() {
    let described = answered("describe describe", None);

    assert_eq!(answered("describe --help", None), described);
    assert_eq!(answered("describe nope --help", None), described);
    assert_eq!(answered("--help", None), answered("describe", None));
    assert_eq!(described.exit(), 0);
}
