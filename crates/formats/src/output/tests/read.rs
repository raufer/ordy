// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line as read: a reader's two duties, and what it refuses.

use serde_json::Value;

use crate::{Code, DEPTH, ExitClass, OUTPUT_SCHEMA, Outcome, Output, ReadError, Reason};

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

/// A reader refuses a line whose `format_version` it does not know before it reads any other field, and a line that nests too deep before it reads the version.
///
/// Scenario: lines that are valid but for their version are read: version 2, version 0, the text `"1"`, version 1.5, version 4294967297, which is 1 once it is cut to 32 bits, and no version at all; the version-2 line also has a `command` of the wrong type. Then a line of version 2 is read whose `result` is 63 lists one inside the other, and one whose `result` is 100.
///
/// Expected behavior:
/// - each of the first six is refused as an unknown version that names what the line gave, `2`, `0`, `"1"`, `1.5`, `4294967297` and `nothing`;
/// - the wrong `command` of the version-2 line is not what is reported;
/// - the version-2 line of 64 levels is refused as an unknown version, and the one of 101 levels as too deep: the depth is judged first, whatever the version;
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
        Output::read(&REFUSAL.replacen(r#""format_version":1"#, r#""format_version":1.5"#, 1)),
        unknown("1.5")
    );
    assert_eq!(
        Output::read(&REFUSAL.replacen(
            r#""format_version":1"#,
            r#""format_version":4294967297"#,
            1
        )),
        unknown("4294967297")
    );
    assert_eq!(
        Output::read(&REFUSAL.replacen(r#""format_version":1,"#, "", 1)),
        unknown("nothing")
    );
    let later =
        |lists: usize| nested(lists).replacen(r#""format_version":1"#, r#""format_version":2"#, 1);
    assert_eq!(Output::read(&later(63)), unknown("2"));
    assert_eq!(Output::read(&later(100)), Err(ReadError::TooDeep));
    assert_eq!(
        ReadError::UnknownVersion("2".to_owned()).to_string(),
        "The line states `format_version` 2, and this reader reads version 1. Read the line with a reader of its own version."
    );
}

/// A reader reads version 1 in its plain spelling alone, and refuses each other spelling of the number 1.
///
/// Scenario: a refusal's line is read as version 1 writes it, its version `1`; then with its version written into the line in each other spelling of the number 1: a fraction, `1.0`; an exponent in either case, `1e0` and `1E0`; both at once, `10e-1`; and `1.0000000000000000001`, which the parser rounds to 1. JSON gives the number 1 no spelling with a sign.
///
/// Expected behavior:
/// - the line that writes `1` is read, and written back as it was given;
/// - each of the five others is refused as an unknown version, holding the number as the parser reads it, `1.0`.
#[test]
fn a_reader_reads_version_1_in_its_plain_spelling_alone() {
    let spelt = |spelling: &str| {
        REFUSAL.replacen(
            r#""format_version":1"#,
            &format!(r#""format_version":{spelling}"#),
            1,
        )
    };
    let spellings = ["1.0", "1e0", "1E0", "10e-1", "1.0000000000000000001"];

    let read = Output::read(REFUSAL).unwrap();

    assert_eq!(read.line(), REFUSAL);
    for spelling in spellings {
        assert_eq!(
            Output::read(&spelt(spelling)),
            Err(ReadError::UnknownVersion("1.0".to_owned())),
            "{spelling}"
        );
    }
}

/// A line that writes its version `1.0` meets the committed schema, and the reader refuses it: the schema states the version by its value, and the plain spelling is the reader's rule alone.
///
/// Scenario: a refusal's line, as version 1 writes it, is given to the validator with the committed schema of an output; then the same line with its version written into it as `1.0`, `1e0`, `1E+0` and `10e-1`, each given to the validator and to the reader.
///
/// Expected behavior:
/// - the line as written meets the schema;
/// - each of the four other spellings meets the schema too;
/// - the reader refuses each of the four as an unknown version, holding `1.0`.
#[test]
fn a_line_that_writes_its_version_1_0_meets_the_schema_and_the_reader_refuses_it() {
    let schema: Value = serde_json::from_str(OUTPUT_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let spelt = |spelling: &str| {
        REFUSAL.replacen(
            r#""format_version":1"#,
            &format!(r#""format_version":{spelling}"#),
            1,
        )
    };
    let spellings = ["1.0", "1e0", "1E+0", "10e-1"];

    let meets = |line: &str| validator.is_valid(&serde_json::from_str(line).unwrap());

    assert!(meets(REFUSAL));
    for spelling in spellings {
        assert!(meets(&spelt(spelling)), "{spelling}");
        assert_eq!(
            Output::read(&spelt(spelling)),
            Err(ReadError::UnknownVersion("1.0".to_owned())),
            "{spelling}"
        );
    }
}

/// Returns a result's line whose `result` is `lists` lists, one inside the other, around a number.
fn nested(lists: usize) -> String {
    format!(
        r#"{{"format_version":1,"ok":true,"command":"importa describe","args":{{}},"result":{}0{},"next_actions":[]}}"#,
        "[".repeat(lists),
        "]".repeat(lists)
    )
}

/// A reader reads a line that nests 64 levels, and refuses one that nests 65.
///
/// Scenario: a result's line is read whose `result` is 63 lists one inside the other, so that with the line's own object it nests 64 levels; then one of 64 lists, which nests 65; then one of 200.
///
/// Expected behavior:
/// - the bound is 64;
/// - the line of 64 levels is read, and says that it nests 64;
/// - the line of 65 levels is refused as too deep, and so is the line of 201, which is not answered as text that is no JSON;
/// - the refusal names the bound, says what to give, and says that a line of a later version needs a reader of that version.
#[test]
fn a_reader_reads_a_line_that_nests_64_levels_and_refuses_one_that_nests_65() {
    assert_eq!(DEPTH, 64);

    assert_eq!(Output::read(&nested(63)).unwrap().depth(), 64);
    assert_eq!(Output::read(&nested(64)), Err(ReadError::TooDeep));
    assert_eq!(Output::read(&nested(200)), Err(ReadError::TooDeep));
    assert_eq!(
        ReadError::TooDeep.to_string(),
        "The line nests objects and lists deeper than 64 levels, and no line of version 1 does. Give the reader one line that `importa` printed; a line of a later version needs a reader of that version."
    );
}

/// A text that holds an escaped quotation mark, or ends with an escaped backslash, does not hide the levels after it.
///
/// Scenario: a result's line is read whose `command` holds an escaped quotation mark, before a `result` of 63 lists and then of 64; then one whose `command` ends with an escaped backslash, before the same two results.
///
/// Expected behavior:
/// - each line of 64 levels is read, and its `command` is the text as given;
/// - each line of 65 levels is refused as too deep: the text ended where it ends, and the lists after it were counted.
#[test]
fn a_text_with_an_escape_does_not_hide_the_levels_after_it() {
    let texts = [
        (r#"importa \"describe"#, "importa \"describe"),
        (r"importa describe \\", "importa describe \\"),
    ];

    for (written, given) in texts {
        let with = |lists: usize| nested(lists).replacen("importa describe", written, 1);

        let read = Output::read(&with(63)).unwrap();

        assert_eq!(read.command(), given);
        assert_eq!(read.depth(), 64);
        assert_eq!(
            Output::read(&with(64)),
            Err(ReadError::TooDeep),
            "{written}"
        );
    }
}

/// A brace or a bracket inside a text is not a level.
///
/// Scenario: a refusal's line is read whose `command` holds a hundred opening brackets and braces after an escaped quotation mark, and whose message ends with a backslash.
///
/// Expected behavior:
/// - the line is read, and its `command` is the text as given;
/// - the line nests three levels: its own object, `error` and `details`.
#[test]
fn a_brace_or_a_bracket_inside_a_text_is_not_a_level() {
    let opened = "[{".repeat(50);
    let line = REFUSAL
        .replacen(
            r#""command":"importa nope""#,
            &format!(r#""command":"importa \"{opened}""#),
            1,
        )
        .replacen(
            "No command of the tree has this path.",
            r"A path ends with \\",
            1,
        );

    let read = Output::read(&line).unwrap();

    assert_eq!(read.command(), format!("importa \"{opened}"));
    assert_eq!(read.depth(), 3);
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
