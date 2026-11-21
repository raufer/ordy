// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `describe` declares: its template, its parameters, its result, its examples and its refusals.

use formats::{Effect, Leaf, Reason, description_schema};
use serde_json::{Map, Value, json};

use crate::describe::{args, run};
use crate::line::ECHO;
use crate::{Command, DESCRIBE};

/// The command lines that the leaf states will be refused, each with its reason.
const REFUSING: [(Reason, &str); 3] = [
    (Reason::UnknownName, "importa describe nope"),
    (Reason::UnknownOption, "importa describe --nope"),
    (
        Reason::InvalidSetting,
        "IMPORTA_OUTPUT=loud importa describe",
    ),
];

/// Returns `schema` as the object it is, and an empty object for any other value.
fn object(schema: Value) -> Map<String, Value> {
    match schema {
        Value::Object(fields) => fields,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    }
}

/// Returns the leaf `describe` as a command of the tree.
pub(crate) fn command() -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "name": {
                "description": "The path of a leaf of the tree; its words may be given apart.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let leaf = Leaf {
        path: DESCRIBE.to_owned(),
        description: "Describe the command tree, or one leaf of it.".to_owned(),
        template: "importa describe [<name>]".to_owned(),
        parameters: object(parameters),
        result: object(description_schema()),
        examples: vec![
            "importa describe".to_owned(),
            "importa describe describe".to_owned(),
        ],
        effect: Effect::Read,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::new(leaf, args::resolve, run::run),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
