// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering for a person: the fields it shows, and the characters it never sends.

use formats::{NextAction, Outcome, Output, Refusal};
use serde_json::{Map, json};

use crate::render;

/// The rendering shows each field of the line under its own name, in the line's order, and nothing else.
///
/// Scenario: the refusal of `importa describe nope`, with its arguments and one next action, is rendered.
///
/// Expected behavior:
/// - each field of the line stands on a line of its own, `name: value`, in the line's order;
/// - the fields of `args`, of `error` and of `details` are indented under them, two spaces a level;
/// - each next action stands under a `-`, its two fields indented.
#[test]
fn the_rendering_shows_each_field_of_the_line_in_order_and_nothing_else() {
    let mut args = Map::new();
    args.insert("name".to_owned(), json!("nope"));
    let output = Output::new(
        "importa describe",
        Outcome::Refusal {
            args: Some(args),
            refusal: Refusal::unknown_name("nope"),
        },
        vec![NextAction::new("importa describe", "List every leaf.")],
    );

    assert_eq!(
        render(&output),
        "format_version: 1
ok: false
command: importa describe
args:
  name: nope
error:
  code: not_found
  reason: unknown_name
  message: No leaf of the tree has the path that was asked about.
  details:
    name: nope
fix: Ask about a path of the tree: the next actions describe the nearest leaf and list every leaf.
next_actions:
  -
    command: importa describe
    description: List every leaf.
"
    );
}

/// An empty object and an empty list are rendered `none`, and a value that is not text as JSON writes it.
///
/// Scenario: a result with no argument and no next action, whose result holds a list of two numbers, `null` and `true`, is rendered.
///
/// Expected behavior:
/// - `args` and `next_actions` are each rendered `none`;
/// - each item of the list stands after a `-`, and `null` and `true` as those words.
#[test]
fn an_empty_object_and_an_empty_list_are_rendered_none() {
    let output = Output::new(
        "importa describe",
        Outcome::Result {
            args: Map::new(),
            result: json!({ "counts": [1, 2], "missing": null, "whole": true }),
        },
        Vec::new(),
    );

    assert_eq!(
        render(&output),
        "format_version: 1
ok: true
command: importa describe
args: none
result:
  counts:
    - 1
    - 2
  missing: null
  whole: true
next_actions: none
"
    );
}

/// The rendering writes as an escape every character that the line escapes, and every control character.
///
/// Scenario: a refusal echoes, one at a time, a name that holds each character from U+0000 to U+2100, which is every character that section 8 of the page names and many that it does not; each output is rendered, and written as its line.
///
/// Expected behavior:
/// - a character that the line does not carry raw is rendered as `\u` and its four lower-case hexadecimal digits;
/// - so is each single character and each end of each range that the page names: U+007F, U+009F, U+061C, U+200E, U+200F, U+2028, U+2029, U+202A, U+202E, U+2066 and U+2069;
/// - those are 79 characters: the 32 from U+0000 to U+001F, the 33 from U+007F to U+009F, and the 14 others that the page names;
/// - every other character is rendered as it is, a quotation mark and a backslash among them;
/// - the only control characters of a rendering are the line feeds that end its lines.
#[test]
fn the_rendering_writes_as_an_escape_every_character_that_the_line_escapes() {
    let named = [
        0x7f, 0x9f, 0x61c, 0x200e, 0x200f, 0x2028, 0x2029, 0x202a, 0x202e, 0x2066, 0x2069,
    ];
    let mut escaped = Vec::new();

    for code in 0..=0x2100_u32 {
        let character = char::from_u32(code).unwrap();
        let output = Output::new(
            "importa describe",
            Outcome::Refusal {
                args: None,
                refusal: Refusal::unknown_name(&format!("a{character}b")),
            },
            Vec::new(),
        );

        let rendering = render(&output);

        let shown = if output.line().contains(character) {
            format!("    name: a{character}b\n")
        } else {
            escaped.push(code);
            format!("    name: a\\u{code:04x}b\n")
        };
        assert!(rendering.contains(&shown), "U+{code:04X}: {rendering}");
        let lines = rendering.lines().count();
        let controls = rendering.chars().filter(|c| c.is_control()).count();
        assert_eq!(controls, lines, "U+{code:04X}");
    }

    for code in named {
        assert!(escaped.contains(&code), "U+{code:04X}");
    }
    assert_eq!(escaped.len(), 32 + 33 + 14);
}

/// A key is rendered as a text is: a character that the line escapes is written as its escape.
///
/// Scenario: a result whose one argument has a key that holds an escape character and a bidirectional override is rendered.
///
/// Expected behavior:
/// - the key is rendered with each of the two characters as `\u` and four hexadecimal digits;
/// - neither character stands raw in the rendering.
#[test]
fn a_key_is_rendered_as_a_text_is() {
    let mut args = Map::new();
    args.insert("k\u{1b}\u{202e}".to_owned(), json!(1));
    let output = Output::new(
        "importa describe",
        Outcome::Result {
            args,
            result: json!(null),
        },
        Vec::new(),
    );

    let rendering = render(&output);

    let expected = ["  k", "u001b", "u202e: 1\n"].join("\\");
    assert!(rendering.contains(&expected), "{rendering}");
    assert!(!rendering.contains(['\u{1b}', '\u{202e}']));
}
