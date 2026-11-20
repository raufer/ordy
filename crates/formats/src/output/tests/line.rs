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

/// A line escapes every character that could end it for some reader or steer a terminal.
///
/// Scenario: a refusal echoes a name that holds a line feed, an escape, a delete, a control of the second block, a line separator, a paragraph separator and a bidirectional override, then two letters with accents.
///
/// Expected behavior:
/// - each of those characters is written as `\n` or as `\u` and four lower-case hexadecimal digits, and none stands raw in the line;
/// - a character that is none of them, such as `é`, is written as it is;
/// - the line holds no line feed, and read back it gives the same name.
#[test]
fn a_line_escapes_every_character_that_could_end_it_or_steer_a_terminal() {
    let name = "a\n\u{1b}\u{7f}\u{9b}\u{2028}\u{2029}\u{202e}é";
    let output = Output::new(
        "importa describe",
        Outcome::Refusal {
            args: None,
            refusal: Refusal::unknown_name(name),
        },
        Vec::new(),
    );

    let line = output.line();

    assert!(
        line.contains(r#""details":{"name":"a\n\u001b\u007f\u009b\u2028\u2029\u202eé"}"#),
        "{line}"
    );
    assert!(!line.contains('\n'));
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
