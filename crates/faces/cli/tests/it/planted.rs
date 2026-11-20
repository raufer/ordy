// SPDX-License-Identifier: MIT OR Apache-2.0
//! Leaves made wrong: each check of the census, run on a tree that holds the program's own leaves and one leaf with a planted fault, must find that leaf and nothing else.

use formats::{Effect, Leaf, NextAction, Outcome, Reason};
use importa_cli::{Command, Ran, Tree, tree};
use serde_json::{Map, Value, json};

use crate::census::{declarations, next_actions, refusals, results};

/// Returns no argument, whatever the words.
fn resolve(_: &[String]) -> Map<String, Value> {
    Map::new()
}

/// Runs a planted leaf: it returns a number, and offers a next action that names no leaf.
fn run(_: &Tree, args: Map<String, Value>) -> Ran {
    let result = json!(7);
    let next_actions = vec![NextAction::new(
        "importa nope",
        "A command that the tree lacks.",
    )];
    (Outcome::Result { args, result }, next_actions)
}

/// Returns a leaf at `path` that is well made but for what a case then changes: it declares a number as its result, and its one example calls it.
fn leaf(path: &str) -> Leaf {
    let object = |schema: Value| match schema {
        Value::Object(fields) => fields,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    };
    Leaf {
        path: path.to_owned(),
        description: "A planted leaf.".to_owned(),
        template: format!("importa {path}"),
        parameters: object(json!({ "type": "object", "additionalProperties": false })),
        result: object(json!({ "type": "integer" })),
        examples: vec![format!("importa {path}")],
        effect: Effect::Read,
        errors: Vec::new(),
    }
}

/// Returns the program's tree with `planted` added after its own leaves.
fn with(planted: Command) -> Tree {
    let mut commands = tree().commands().to_vec();
    commands.push(planted);
    Tree::new(commands)
}

/// A leaf whose declarations are not in the page's form is found by the check of declarations.
///
/// Scenario: a leaf is planted whose path holds a capital letter and an underscore, whose description is no sentence, whose template and example call another command, and whose `result` is no JSON Schema.
///
/// Expected behavior:
/// - the check finds the path, the description, the template, the example and the schema, each once, all of the planted leaf;
/// - it finds nothing of the program's own leaves.
#[test]
fn a_leaf_whose_declarations_are_not_in_the_page_s_form_is_found() {
    let mut planted = leaf("Graph_Reach");
    planted.description = "No sentence".to_owned();
    planted.template = "importa reach".to_owned();
    planted.examples = vec!["importa reach".to_owned()];
    planted.result.insert("type".to_owned(), json!(7));

    let found = declarations(&with(Command::new(planted, resolve, run)));

    assert_eq!(
        found,
        [
            "`Graph_Reach`: the path is not lower-case words, one space apart.",
            "`Graph_Reach`: the description is not a sentence.",
            "`Graph_Reach`: the template does not begin with `importa Graph_Reach`.",
            "`Graph_Reach`: the example `importa reach` does not call the leaf.",
            "`Graph_Reach`: `result` is no JSON Schema.",
        ]
    );
}

/// A leaf whose real result does not meet the schema it declares is found by the check of results.
///
/// Scenario: a leaf is planted that declares a text as its result and returns a number; a second tree holds a leaf whose example names no leaf.
///
/// Expected behavior:
/// - the first is found: its example's result does not meet its `result`;
/// - the second is found: its example is refused;
/// - nothing of the program's own leaves is found in either.
#[test]
fn a_leaf_whose_real_result_does_not_meet_its_schema_is_found() {
    let mut wrong = leaf("reach");
    wrong.result.insert("type".to_owned(), json!("string"));
    let mut refused = leaf("reach");
    refused.examples = vec!["importa nope".to_owned()];

    assert_eq!(
        results(&with(Command::new(wrong, resolve, run))),
        ["`importa reach`: the result does not meet the leaf's `result`."]
    );
    assert_eq!(
        results(&with(Command::new(refused, resolve, run))),
        ["`importa nope`: the example is refused."]
    );
}

/// A leaf that lists a reason no line of its own provokes, or states a line that is not refused as stated, is found by the check of refusals.
///
/// Scenario: one leaf is planted that lists `unknown_name` and states no line; another that lists it and states a line of its own that is answered with a result; a third that states the line `importa reach --nope` for `unknown_name`, which is refused `unknown_option`.
///
/// Expected behavior:
/// - the first is found: what it lists is not what it states;
/// - the second is found: its line is not refused;
/// - the third is found: its line is not refused with the reason stated.
#[test]
fn a_leaf_that_lists_a_reason_no_line_of_its_own_provokes_is_found() {
    let mut silent = leaf("reach");
    silent.errors = vec![Reason::UnknownName];
    let mut answered = leaf("reach");
    answered.errors = vec![Reason::UnknownName];
    let answered =
        Command::new(answered, resolve, run).refusing(Reason::UnknownName, "importa reach");
    let mut other = leaf("reach");
    other.errors = vec![Reason::UnknownName];
    let other =
        Command::new(other, resolve, run).refusing(Reason::UnknownName, "importa reach --nope");

    assert_eq!(
        refusals(&with(Command::new(silent, resolve, run))),
        ["`reach`: the reasons it lists are not the reasons of the lines it states."]
    );
    assert_eq!(
        refusals(&with(answered)),
        ["`importa reach`: the line is not refused, and `reach` states `unknown_name`."]
    );
    assert_eq!(
        refusals(&with(other)),
        [
            "`importa reach --nope`: the line is not refused `unknown_name` with its code, its exit class and its keys."
        ]
    );
}

/// A next action that does not run as it is written is found by the check of next actions.
///
/// Scenario: a leaf is planted whose answer offers `importa nope`, which names no leaf.
///
/// Expected behavior:
/// - the check finds that next action, once, after the leaf's own example;
/// - it finds nothing of the program's own leaves.
#[test]
fn a_next_action_that_does_not_run_as_it_is_written_is_found() {
    let found = next_actions(&with(Command::new(leaf("reach"), resolve, run)));

    assert_eq!(
        found,
        ["`importa nope`, a next action of `importa reach`, does not run as it is written."]
    );
}
