// SPDX-License-Identifier: MIT OR Apache-2.0
//! The planted leaf `sample`: made well, and each way of running it that one case of `planted.rs` needs.

use formats::{Effect, Leaf, NextAction, Outcome, Output, Reason, Refusal};
use ordy_cli::{Command, Ran, Resolve, Run, Tree};
use serde_json::{Map, Value, json};

/// The three lines that every leaf states, since a line to any leaf can meet their reasons: the last holds a word whose bytes are `a` and `0xff`, which is no UTF-8.
const SHARED: [(Reason, &str); 3] = [
    (Reason::UnknownOption, "ordy sample --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy sample"),
    (Reason::InvalidWord, "ordy sample $'a\\xff'"),
];

/// The command that lists the tree, which a well-made answer offers next.
const LISTING: &str = "ordy describe";

/// Returns `schema` as the object it is, and an empty object for any other value.
fn object(schema: Value) -> Map<String, Value> {
    match schema {
        Value::Object(fields) => fields,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    }
}

/// Returns the leaf `sample`, well made: it takes no argument, returns a whole number, gives one example, and lists the two reasons that a line to any leaf can meet.
pub(crate) fn leaf() -> Leaf {
    Leaf {
        path: "sample".to_owned(),
        description: "A planted leaf.".to_owned(),
        template: "ordy sample".to_owned(),
        parameters: object(json!({ "type": "object", "additionalProperties": false })),
        result: object(json!({ "type": "integer" })),
        examples: vec!["ordy sample".to_owned()],
        effect: Effect::Read,
        errors: SHARED.iter().map(|(reason, _)| *reason).collect(),
    }
}

/// Returns `leaf` as a command that states the two shared lines.
pub(crate) fn command(leaf: Leaf, resolve: Resolve, run: Run) -> Command {
    SHARED.iter().fold(
        Command::new(leaf, resolve, run),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}

/// Returns `sample` as a command that takes a name, also lists `unknown_name`, and states that `line` provokes it, run by `run`.
pub(crate) fn refusing_on(line: &'static str, run: Run) -> Command {
    let mut listing = leaf();
    listing.template.push_str(" [<name>]");
    listing.parameters = object(json!({
        "type": "object",
        "properties": { "name": { "type": "string" } },
        "additionalProperties": false
    }));
    listing.errors.push(Reason::UnknownName);
    command(listing, named, run).refusing(Reason::UnknownName, line)
}

/// Returns `sample` as [`refusing_on`] makes it, stating that `ordy sample nope` provokes `unknown_name`.
pub(crate) fn refusing(run: Run) -> Command {
    refusing_on("ordy sample nope", run)
}

/// Returns the program's tree with `planted` added after its own leaves.
pub(crate) fn with(planted: Command) -> Tree {
    let mut commands = crate::profile::program().commands().to_vec();
    commands.push(planted);
    Tree::new(commands)
}

/// Returns no argument, whatever the words.
pub(crate) fn none(_: &[String]) -> Map<String, Value> {
    Map::new()
}

/// Returns the words, joined by one space, as the argument `name`, and no argument when there is no word.
fn named(words: &[String]) -> Map<String, Value> {
    if words.is_empty() {
        Map::new()
    } else {
        object(json!({ "name": words.join(" ") }))
    }
}

/// Returns an argument that `sample` does not declare.
pub(crate) fn undeclared(_: &[String]) -> Map<String, Value> {
    object(json!({ "x": 1 }))
}

/// Returns a result of the number 7 with `next_actions`.
fn seven(args: Map<String, Value>, next_actions: &[&str]) -> Ran {
    let next_actions = next_actions
        .iter()
        .map(|command| NextAction::new(*command, "A planted next action."))
        .collect();
    let result = json!(7);
    (Outcome::Result { args, result }, next_actions)
}

/// Runs `sample` well: the number 7, and a next action that lists the tree.
pub(crate) fn well(_: &Tree, args: Map<String, Value>) -> Ran {
    seven(args, &[LISTING])
}

/// Runs `sample` with no next action.
pub(crate) fn no_next(_: &Tree, args: Map<String, Value>) -> Ran {
    seven(args, &[])
}

/// Runs `sample` with a next action that names no leaf.
pub(crate) fn next_names_no_leaf(_: &Tree, args: Map<String, Value>) -> Ran {
    seven(args, &["ordy nope"])
}

/// Runs `sample` with a next action that holds a placeholder, and would run all the same.
pub(crate) fn next_holds_a_placeholder(_: &Tree, args: Map<String, Value>) -> Ran {
    seven(args, &["ordy describe --help <name>"])
}

/// Runs `sample` with a next action that sets a variable, and would run all the same.
pub(crate) fn next_sets_a_variable(_: &Tree, args: Map<String, Value>) -> Ran {
    seven(args, &["ORDY_OUTPUT=human ordy describe"])
}

/// Runs `sample` with a next action that does not begin with the program's name, so that the line fails the schema of an output.
pub(crate) fn next_without_the_program(_: &Tree, args: Map<String, Value>) -> Ran {
    seven(args, &["describe"])
}

/// Runs `sample` with a result of 70 lists, one inside the other.
pub(crate) fn deep(_: &Tree, args: Map<String, Value>) -> Ran {
    let result = (0..70).fold(json!(7), |inner, _| json!([inner]));
    let (_, next_actions) = seven(Map::new(), &[LISTING]);
    (Outcome::Result { args, result }, next_actions)
}

/// Returns a refusal as a line carries it, with `reason`, `code` and `details` as given, which no constructor would make.
fn read_refusal(reason: &str, code: &str, details: &str) -> Refusal {
    let line = format!(
        r#"{{"format_version":1,"ok":false,"command":"ordy sample","error":{{"code":"{code}","reason":"{reason}","message":"A planted refusal.","details":{details}}},"fix":"A planted fix.","next_actions":[]}}"#
    );
    match Output::read(&line).as_ref().map(Output::outcome) {
        Ok(Outcome::Refusal { refusal, .. }) => refusal.clone(),
        Ok(Outcome::Result { .. }) | Err(_) => Refusal::unknown_name("x"),
    }
}

/// Returns what a `sample` that takes a name gives: with no name, what [`well`] gives, as its example needs; with a name, `refusal`, carrying `carried` as its arguments and offering `next`.
fn refused(
    args: Map<String, Value>,
    refusal: Refusal,
    carried: Option<Map<String, Value>>,
    next: &str,
) -> Ran {
    if !args.contains_key("name") {
        return seven(args, &[LISTING]);
    }
    let outcome = Outcome::Refusal {
        args: Some(carried.unwrap_or(args)),
        refusal,
    };
    let (_, next_actions) = seven(Map::new(), &[next]);
    (outcome, next_actions)
}

/// Refuses a name `unknown_name`, as its constructor makes it.
pub(crate) fn refuses_well(_: &Tree, args: Map<String, Value>) -> Ran {
    refused(args, Refusal::unknown_name("nope"), None, LISTING)
}

/// Refuses a name under another reason's name, `unknown_thing`, with the code and the key of `unknown_name`.
pub(crate) fn refuses_under_another_name(_: &Tree, args: Map<String, Value>) -> Ran {
    let refusal = read_refusal("unknown_thing", "not_found", r#"{"name":"nope"}"#);
    refused(args, refusal, None, LISTING)
}

/// Refuses a name `unknown_name` under the code `usage`, which is not its code.
pub(crate) fn refuses_under_another_code(_: &Tree, args: Map<String, Value>) -> Ran {
    let refusal = read_refusal("unknown_name", "usage", r#"{"name":"nope"}"#);
    refused(args, refusal, None, LISTING)
}

/// Refuses a name `unknown_name` with a key that the reason does not declare.
pub(crate) fn refuses_with_other_keys(_: &Tree, args: Map<String, Value>) -> Ran {
    let refusal = read_refusal("unknown_name", "not_found", r#"{"other":"nope"}"#);
    refused(args, refusal, None, LISTING)
}

/// Refuses a name `unknown_name` with an argument that `sample` does not declare.
pub(crate) fn refuses_with_undeclared_args(_: &Tree, args: Map<String, Value>) -> Ran {
    let carried = Some(undeclared(&[]));
    refused(args, Refusal::unknown_name("nope"), carried, LISTING)
}

/// Refuses a name `unknown_name` with a next action that does not begin with the program's name, so that the line fails the schema of an output.
pub(crate) fn refuses_with_a_line_off_the_schema(_: &Tree, args: Map<String, Value>) -> Ran {
    refused(args, Refusal::unknown_name("nope"), None, "describe")
}
