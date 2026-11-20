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

/// The rendering sends a terminal no control character: each is written as its escape.
///
/// Scenario: a refusal echoes a name that holds an escape sequence that clears a screen, a line feed, a tab, a delete and a bidirectional override.
///
/// Expected behavior:
/// - the name is rendered with each of those characters as `\u` and four hexadecimal digits;
/// - the only control characters of the whole rendering are the line feeds that end its lines.
#[test]
fn the_rendering_sends_a_terminal_no_control_character() {
    let name = "x\u{1b}[2J\n\t\u{7f}\u{202e}y";
    let output = Output::new(
        "importa describe",
        Outcome::Refusal {
            args: None,
            refusal: Refusal::unknown_name(name),
        },
        Vec::new(),
    );

    let rendering = render(&output);

    let expected = [
        "    name: x",
        "u001b[2J",
        "u000a",
        "u0009",
        "u007f",
        "u202ey\n",
    ]
    .join("\\");
    assert!(rendering.contains(&expected), "{rendering}");
    let lines = rendering.lines().count();
    let controls = rendering.chars().filter(|c| c.is_control()).count();
    assert_eq!(controls, lines);
    assert!(!rendering.contains('\u{202e}'));
}
