// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line as written: its fields, their order, what a refusal carries, the escapes and the schema.

use serde_json::{Map, Value, json};

use crate::{ExitClass, NextAction, OUTPUT_SCHEMA, Outcome, Output, Refusal};

/// Returns the result of a `describe` that was given no argument and returns an empty tree.
fn result() -> Output {
    Output::new(
        "importa describe",
        Outcome::Result {
            args: Map::new(),
            result: json!({ "tree": { "leaves": [], "options": [] } }),
        },
        vec![NextAction::new(
            "importa describe describe",
            "Describe `describe`.",
        )],
    )
}

/// Returns the refusal of `importa describe nope`, with the arguments that the leaf read.
fn refusal() -> Output {
    let mut args = Map::new();
    args.insert("name".to_owned(), json!("nope"));
    Output::new(
        "importa describe",
        Outcome::Refusal {
            args: Some(args),
            refusal: Refusal::unknown_name("nope"),
        },
        vec![NextAction::new("importa describe", "List every leaf.")],
    )
}

/// Returns whether `line` meets the committed schema of an output.
fn meets_the_schema(line: &str) -> bool {
    let schema: Value = serde_json::from_str(OUTPUT_SCHEMA).unwrap();
    let instance: Value = serde_json::from_str(line).unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .is_valid(&instance)
}

/// A result's line holds the fields of the page, in the page's order.
///
/// Scenario: the output of a `describe` that ran with no argument is written as its line.
///
/// Expected behavior:
/// - the line is `format_version`, `ok`, `command`, `args`, `result` and `next_actions`, in that order, with no space between tokens;
/// - `ok` is `true`, `args` is `{}`, and the line carries neither `error` nor `fix`.
#[test]
fn a_result_s_line_holds_the_fields_of_the_page_in_order() {
    assert_eq!(
        result().line(),
        r#"{"format_version":1,"ok":true,"command":"importa describe","args":{},"result":{"tree":{"leaves":[],"options":[]}},"next_actions":[{"command":"importa describe describe","description":"Describe `describe`."}]}"#
    );
}

/// A refusal's line holds `error` and `fix`, and no `result`.
///
/// Scenario: the refusal of `importa describe nope` is written as its line.
///
/// Expected behavior:
/// - `ok` is `false`, and `error` holds `code`, `reason`, `message` and `details`, in that order;
/// - `fix` stands beside `error`, not inside it, and `next_actions` closes the line;
/// - the line carries no `result`.
#[test]
fn a_refusal_s_line_holds_error_and_fix_and_no_result() {
    assert_eq!(
        refusal().line(),
        r#"{"format_version":1,"ok":false,"command":"importa describe","args":{"name":"nope"},"error":{"code":"not_found","reason":"unknown_name","message":"No leaf of the tree has the path that was asked about.","details":{"name":"nope"}},"fix":"Ask about a path of the tree: the next actions describe the nearest leaf and list every leaf.","next_actions":[{"command":"importa describe","description":"List every leaf."}]}"#
    );
}

/// A refusal made before a leaf read its words carries no `args`.
///
/// Scenario: the refusal of `importa nope`, which names no leaf, is written with no arguments and no next action.
///
/// Expected behavior:
/// - the line has no `args` field;
/// - `next_actions` is present and empty.
#[test]
fn a_refusal_made_before_a_leaf_read_its_words_carries_no_args() {
    let output = Output::new(
        "importa nope",
        Outcome::Refusal {
            args: None,
            refusal: Refusal::unknown_command("nope"),
        },
        Vec::new(),
    );

    assert_eq!(
        output.line(),
        r#"{"format_version":1,"ok":false,"command":"importa nope","error":{"code":"usage","reason":"unknown_command","message":"No command of the tree has this path.","details":{"command":"nope"}},"fix":"Call a command of the tree: the next actions describe the nearest leaf and list every leaf.","next_actions":[]}"#
    );
}

/// A result exits with success, and a refusal with the class of its code.
///
/// Scenario: a result, a refusal whose code is `not_found` and one whose code is `usage` are each asked for their exit class.
///
/// Expected behavior:
/// - the result gives `0`;
/// - the refusals give `3` and `2`.
#[test]
fn a_result_exits_with_success_and_a_refusal_with_the_class_of_its_code() {
    let usage = Output::new(
        "importa describe",
        Outcome::Refusal {
            args: None,
            refusal: Refusal::unknown_option("--nope"),
        },
        Vec::new(),
    );

    assert_eq!(result().exit_class(), ExitClass::Success);
    assert_eq!(refusal().exit_class().number(), 3);
    assert_eq!(usage.exit_class().number(), 2);
}

/// The ranges of characters that the page says a line escapes beyond what JSON asks, each by its two ends.
const ESCAPED: [(u32, u32); 6] = [
    (0x7f, 0x9f),
    (0x2028, 0x2029),
    (0x61c, 0x61c),
    (0x200e, 0x200f),
    (0x202a, 0x202e),
    (0x2066, 0x2069),
];

/// The characters that stand just outside those ranges, which the page leaves as they are.
const BESIDE: [u32; 10] = [
    0x7e, 0xa0, 0x61b, 0x61d, 0x200d, 0x2010, 0x2027, 0x202f, 0x2065, 0x206a,
];

/// Returns the line of a refusal that echoes `name`.
fn echoing(name: &str) -> String {
    Output::new(
        "importa describe",
        Outcome::Refusal {
            args: None,
            refusal: Refusal::unknown_name(name),
        },
        Vec::new(),
    )
    .line()
}

/// A line escapes every character that the page names, and no character beside them.
///
/// Scenario: a refusal echoes, one at a time, every character of every range that section 8 of the page gives: U+007F to U+009F, U+2028, U+2029, U+061C, U+200E, U+200F, U+202A to U+202E and U+2066 to U+2069; then each character that stands just outside a range.
///
/// Expected behavior:
/// - each character of a range, both its ends among them, is written as `\u` and its four lower-case hexadecimal digits, and does not stand raw in the line;
/// - read back, the line gives the same character;
/// - each character just outside a range, such as U+007E, U+00A0 and U+202F, is written as it is.
#[test]
fn a_line_escapes_every_character_that_the_page_names_and_no_character_beside_them() {
    for (first, last) in ESCAPED {
        for code in first..=last {
            let character = char::from_u32(code).unwrap();
            let name = format!("a{character}b");

            let line = echoing(&name);

            let escaped = format!(r#""details":{{"name":"a\u{code:04x}b"}}"#);
            assert!(line.contains(&escaped), "U+{code:04X}: {line}");
            assert!(!line.contains(character), "U+{code:04X}");
            let read = Output::read(&line).unwrap();
            let Outcome::Refusal { refusal, .. } = read.outcome() else {
                panic!("the line is a refusal");
            };
            assert_eq!(refusal.details()["name"], name.as_str());
        }
    }
    for code in BESIDE {
        let character = char::from_u32(code).unwrap();

        let line = echoing(&format!("a{character}b"));

        let raw = format!(r#""details":{{"name":"a{character}b"}}"#);
        assert!(line.contains(&raw), "U+{code:04X}: {line}");
    }
}

/// A line holds none of the characters U+0000 to U+001F raw, nor a quotation mark or a backslash unescaped.
///
/// Scenario: a refusal echoes a name made of every character from U+0000 to U+001F, then a quotation mark and a backslash.
///
/// Expected behavior:
/// - the line holds no control character at all, and so no line feed;
/// - the quotation mark and the backslash are each written after a backslash;
/// - read back, the line gives the same name.
#[test]
fn a_line_holds_no_control_character_raw_nor_a_quotation_mark_unescaped() {
    let controls: String = (0..0x20_u32).filter_map(char::from_u32).collect();
    let name = format!("{controls}\"\\");
    let output = Output::new(
        "importa describe",
        Outcome::Refusal {
            args: None,
            refusal: Refusal::unknown_name(&name),
        },
        Vec::new(),
    );

    let line = output.line();

    assert_eq!(line.chars().filter(|c| c.is_control()).count(), 0);
    assert!(line.contains(r#"\u001f\"\\"}}"#), "{line}");
    assert_eq!(Output::read(&line).unwrap(), output);
}

/// Every line meets the committed schema, and the schema admits a field that a later release adds.
///
/// Scenario: a result's line, a refusal's line, and variants of them are checked against `schemas/output.v1.json`.
///
/// Expected behavior:
/// - the result's line and the refusal's line are valid;
/// - a result's line with a field that the schema does not name is valid;
/// - a refusal's line with no `fix`, a line of `format_version` 2, a line with an empty `command` and a line whose `command` does not begin with the program's name are each refused.
#[test]
fn every_line_meets_the_committed_schema_which_admits_an_added_field() {
    let (result, refusal) = (result().line(), refusal().line());

    assert!(meets_the_schema(&result));
    assert!(meets_the_schema(&refusal));
    assert!(meets_the_schema(&result.replacen(
        r#""ok":true"#,
        r#""ok":true,"added_later":[1]"#,
        1
    )));
    let without_fix = refusal.replacen(
        r#","fix":"Ask about a path of the tree: the next actions describe the nearest leaf and list every leaf.""#,
        "",
        1,
    );
    assert_ne!(without_fix, refusal);
    assert!(!meets_the_schema(&without_fix));
    assert!(!meets_the_schema(&result.replacen(
        r#""format_version":1"#,
        r#""format_version":2"#,
        1
    )));
    assert!(!meets_the_schema(&result.replacen(
        r#""command":"importa describe""#,
        r#""command":"""#,
        1
    )));
    assert!(!meets_the_schema(&result.replacen(
        r#""command":"importa describe""#,
        r#""command":"describe""#,
        1
    )));
}

/// No object of a line is closed in the schema: a field added inside any of them still meets it.
///
/// Scenario: a refusal's line is checked against `schemas/output.v1.json` with a field that version 1 does not name added at the top, inside `error`, inside `details`, inside `args` and inside a next action, one at a time; then a result's line with one inside a next action.
///
/// Expected behavior:
/// - each of the six lines differs from the line it was made from, and is valid.
#[test]
fn no_object_of_a_line_is_closed_in_the_schema() {
    let refusal = refusal().line();
    let added = [
        (r#""ok":false"#, r#""ok":false,"added_later":1"#),
        (r#""error":{"#, r#""error":{"added_later":1,"#),
        (r#""details":{"#, r#""details":{"added_later":1,"#),
        (r#""args":{"#, r#""args":{"added_later":1,"#),
        (
            r#""next_actions":[{"#,
            r#""next_actions":[{"added_later":1,"#,
        ),
    ];

    for (from, to) in added {
        let later = refusal.replacen(from, to, 1);
        assert_ne!(later, refusal, "{from}");
        assert!(meets_the_schema(&later), "{later}");
    }
    let result = result().line();
    let later = result.replacen(
        r#""next_actions":[{"#,
        r#""next_actions":[{"added_later":1,"#,
        1,
    );
    assert_ne!(later, result);
    assert!(meets_the_schema(&later), "{later}");
}
