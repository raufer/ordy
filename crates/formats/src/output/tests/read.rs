// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line as read: a reader's two duties, and what it refuses.

use crate::{Code, ExitClass, Outcome, Output, ReadError, Reason};

/// A refusal's line, as version 1 writes it.
const REFUSAL: &str = r#"{"format_version":1,"ok":false,"command":"importa nope","error":{"code":"usage","reason":"unknown_command","message":"No command of the tree has this path.","details":{"command":"nope"}},"fix":"Call a command of the tree: the next actions describe the nearest leaf and list every leaf.","next_actions":[{"command":"importa describe","description":"List every leaf."}]}"#;

/// A reader ignores a field that it does not know.
///
/// Scenario: a later writer's line carries a field that version 1 does not name at the top, inside `error` and inside a next action; the same line without those fields is read beside it.
///
/// Expected behavior:
/// - both lines are read, and give the same output;
/// - written back, the output holds none of the unknown fields.
#[test]
fn a_reader_ignores_a_field_that_it_does_not_know() {
    let later = r#"{"format_version":1,"trace":"t1","ok":false,"command":"importa nope","error":{"code":"usage","reason":"unknown_command","retryable":false,"message":"No command of the tree has this path.","details":{"command":"nope"}},"fix":"Call a command of the tree: the next actions describe the nearest leaf and list every leaf.","next_actions":[{"command":"importa describe","params":{},"description":"List every leaf."}]}"#;

    let read = Output::read(later).unwrap();

    assert_eq!(read, Output::read(REFUSAL).unwrap());
    assert_eq!(read.line(), REFUSAL);
}

/// A reader refuses a line whose `format_version` it does not know, before it reads anything else.
///
/// Scenario: lines that are valid but for their version are read: version 2, version 0, the text `"1"`, and no version at all; the version-2 line also has a `command` of the wrong type.
///
/// Expected behavior:
/// - each is refused as an unknown version that names what the line gave, `2`, `0`, `"1"` and `nothing`;
/// - the wrong `command` of the version-2 line is not what is reported;
/// - the refusal says what happened and what to do.
#[test]
fn a_reader_refuses_a_format_version_that_it_does_not_know() {
    let unknown = |found: &str| Err(ReadError::UnknownVersion(found.to_owned()));

    assert_eq!(
        Output::read(r#"{"format_version":2,"ok":true,"command":7}"#),
        unknown("2")
    );
    assert_eq!(
        Output::read(&REFUSAL.replacen(r#""format_version":1"#, r#""format_version":0"#, 1)),
        unknown("0")
    );
    assert_eq!(
        Output::read(&REFUSAL.replacen(r#""format_version":1"#, r#""format_version":"1""#, 1)),
        unknown("\"1\"")
    );
    assert_eq!(
        Output::read(&REFUSAL.replacen(r#""format_version":1,"#, "", 1)),
        unknown("nothing")
    );
    assert_eq!(
        ReadError::UnknownVersion("2".to_owned()).to_string(),
        "The line states `format_version` 2, and this reader reads version 1. Read the line with a reader of its own version."
    );
}

/// A reader keeps a reason that it does not know, and still has the code, the fix and the exit class.
///
/// Scenario: a later writer's refusal carries the reason `held_back`, which the registry of version 1 does not hold, under the code `refused`.
///
/// Expected behavior:
/// - the line is read, and its reason is kept by its name;
/// - the reason is no member of the registry;
/// - the code is `refused`, the exit class is `4`, and the fix is the line's own.
#[test]
fn a_reader_keeps_a_reason_that_it_does_not_know_and_still_has_the_code() {
    let later = r#"{"format_version":1,"ok":false,"command":"importa describe","error":{"code":"refused","reason":"held_back","message":"A later version refuses this.","details":{}},"fix":"Do what a later version says.","next_actions":[]}"#;

    let read = Output::read(later).unwrap();
    let Outcome::Refusal { refusal, args } = read.outcome() else {
        panic!("the line is a refusal");
    };

    assert_eq!(refusal.reason(), "held_back");
    assert_eq!(refusal.known(), None);
    assert_eq!(refusal.code(), Code::Refused);
    assert_eq!(refusal.fix(), "Do what a later version says.");
    assert_eq!(args, &None);
    assert_eq!(read.exit_class(), ExitClass::Refused);
}

/// A reader reads each field by its name, whatever the order.
///
/// Scenario: the fields of a refusal's line are given in the reverse of the written order.
///
/// Expected behavior:
/// - the line is read as the same output as the line in the written order;
/// - its reason is the registry's `unknown_command`.
#[test]
fn a_reader_reads_each_field_by_its_name_whatever_the_order() {
    let reversed = r#"{"next_actions":[{"description":"List every leaf.","command":"importa describe"}],"fix":"Call a command of the tree: the next actions describe the nearest leaf and list every leaf.","error":{"details":{"command":"nope"},"message":"No command of the tree has this path.","reason":"unknown_command","code":"usage"},"command":"importa nope","ok":false,"format_version":1}"#;

    let read = Output::read(reversed).unwrap();

    assert_eq!(read, Output::read(REFUSAL).unwrap());
    let Outcome::Refusal { refusal, .. } = read.outcome() else {
        panic!("the line is a refusal");
    };
    assert_eq!(refusal.known(), Some(Reason::UnknownCommand));
}

/// A reader refuses a line that is not an output of version 1, and names the field.
///
/// Scenario: text that is not JSON, a JSON list, a line whose `ok` is `true` with no `result`, a line with a code that is none of the six, a line with an empty `fix`, and a line whose next action is a text are each read.
///
/// Expected behavior:
/// - the first is refused as not JSON and the second as no object;
/// - each other is refused with the field that is wrong: `result`, `error.code`, `fix`, `next_actions`;
/// - the refusal of a field says what the reader expected and what to give.
#[test]
fn a_reader_refuses_a_line_that_is_not_an_output_and_names_the_field() {
    let field = |line: &str| match Output::read(line) {
        Err(ReadError::Field { field, .. }) => field,
        Ok(_) | Err(_) => "no field",
    };

    assert!(matches!(
        Output::read("importa: not found"),
        Err(ReadError::NotJson(_))
    ));
    assert_eq!(Output::read("[1]"), Err(ReadError::NotAnObject));
    assert_eq!(
        field(
            r#"{"format_version":1,"ok":true,"command":"importa describe","args":{},"next_actions":[]}"#
        ),
        "result"
    );
    assert_eq!(
        field(&REFUSAL.replacen(r#""code":"usage""#, r#""code":"teapot""#, 1)),
        "error.code"
    );
    assert_eq!(
        field(&REFUSAL.replacen(r#""fix":"Call a command of the tree: the next actions describe the nearest leaf and list every leaf.""#, r#""fix":"""#, 1)),
        "fix"
    );
    assert_eq!(
        field(&REFUSAL.replacen(
            r#"[{"command":"importa describe","description":"List every leaf."}]"#,
            r#"["importa describe"]"#,
            1
        )),
        "next_actions"
    );
    assert_eq!(
        ReadError::Field {
            field: "fix",
            expected: "a text that is not empty"
        }
        .to_string(),
        "The line's `fix` is not a text that is not empty. Give the reader a line of version 1, as `importa` printed it."
    );
}
