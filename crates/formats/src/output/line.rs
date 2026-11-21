// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one output: what every command prints, one JSON value on one line.

use serde_json::{Map, Value, json};

use crate::output::text::shield;
use crate::{ExitClass, Refusal};

/// The version of the output's format, which every line carries as `format_version`.
///
/// It is also the number in the name of each committed schema. Adding a
/// field never raises it; a change that an older reader would misread does.
pub const FORMAT_VERSION: u32 = 1;

/// How deep a line nests objects and lists at most, the line's own object counted; a reader may refuse a deeper one.
pub const DEPTH: usize = 64;

/// The program's name, which opens the `command` of every line and of every next action.
pub const PROGRAM: &str = "importa";

/// A command that may follow, written so that it runs as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextAction {
    /// The command, written so that it runs as it is.
    pub command: String,
    /// What the command does, in a sentence.
    pub description: String,
}

impl NextAction {
    /// Returns the next action that runs `command`, which does what `description` says.
    #[must_use]
    pub fn new(command: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            description: description.into(),
        }
    }
}

/// Whether the command ran: what it returns, or how the line refuses, with the arguments it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The command ran.
    Result {
        /// The arguments the leaf ran with, by name, and an empty map when it was given none.
        args: Map<String, Value>,
        /// What the leaf returns, of the form that its description declares.
        result: Value,
    },
    /// The line is a refusal.
    Refusal {
        /// The arguments the leaf read, by name; `None` when the command line was refused before a leaf read any.
        args: Option<Map<String, Value>>,
        /// What the line says of the refusal.
        refusal: Refusal,
    },
}

/// What every command prints: one JSON value, written as one line.
///
/// Its fields in the line are `format_version`, `ok`, `command`, `args`,
/// then `result` when `ok` is `true`, or `error` and `fix` when it is
/// `false`, then `next_actions`. `ok` is written from the [`Outcome`], so a
/// result with an error, or a refusal with a result, cannot be made.
///
/// # Examples
///
/// ```
/// use importa_formats::{NextAction, Outcome, Output};
/// use serde_json::{Map, json};
///
/// let output = Output::new(
///     "importa describe",
///     Outcome::Result { args: Map::new(), result: json!({ "tree": { "leaves": [], "options": [] } }) },
///     vec![NextAction::new("importa describe describe", "Describe `describe`.")],
/// );
/// assert_eq!(
///     output.line(),
///     r#"{"format_version":1,"ok":true,"command":"importa describe","args":{},"result":{"tree":{"leaves":[],"options":[]}},"next_actions":[{"command":"importa describe describe","description":"Describe `describe`."}]}"#,
/// );
/// assert_eq!(output.exit_class().number(), 0);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    command: String,
    outcome: Outcome,
    next_actions: Vec<NextAction>,
}

impl Output {
    /// Returns the output of `command`, with its outcome and the commands that may follow.
    #[must_use]
    pub fn new(
        command: impl Into<String>,
        outcome: Outcome,
        next_actions: Vec<NextAction>,
    ) -> Self {
        Self {
            command: command.into(),
            outcome,
            next_actions,
        }
    }

    /// Returns the program's name and the path of the leaf that answered, or the words that were read as a path.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }

    /// Returns whether the command ran, with the arguments it was given.
    #[must_use]
    pub const fn outcome(&self) -> &Outcome {
        &self.outcome
    }

    /// Returns the commands that may follow.
    #[must_use]
    pub fn next_actions(&self) -> &[NextAction] {
        &self.next_actions
    }

    /// Returns the class that the process exits with: success for a result, and for a refusal the class that its code sets.
    #[must_use]
    pub const fn exit_class(&self) -> ExitClass {
        match &self.outcome {
            Outcome::Result { .. } => ExitClass::Success,
            Outcome::Refusal { refusal, .. } => refusal.code().exit_class(),
        }
    }

    /// Returns the output as a JSON value, its fields in the order of the line.
    #[must_use]
    pub fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), json!(FORMAT_VERSION));
        match &self.outcome {
            Outcome::Result { args, result } => {
                fields.insert("ok".to_owned(), json!(true));
                fields.insert("command".to_owned(), json!(self.command));
                fields.insert("args".to_owned(), Value::Object(args.clone()));
                fields.insert("result".to_owned(), result.clone());
            }
            Outcome::Refusal { args, refusal } => {
                fields.insert("ok".to_owned(), json!(false));
                fields.insert("command".to_owned(), json!(self.command));
                if let Some(args) = args {
                    fields.insert("args".to_owned(), Value::Object(args.clone()));
                }
                let error = json!({
                    "code": refusal.code().name(),
                    "reason": refusal.reason(),
                    "message": refusal.message(),
                    "details": refusal.details(),
                });
                fields.insert("error".to_owned(), error);
                fields.insert("fix".to_owned(), json!(refusal.fix()));
            }
        }
        let next_actions: Vec<Value> = self
            .next_actions
            .iter()
            .map(|next| json!({ "command": next.command, "description": next.description }))
            .collect();
        fields.insert("next_actions".to_owned(), Value::Array(next_actions));
        Value::Object(fields)
    }

    /// Returns how deep the line nests objects and lists, the line's own object counted.
    ///
    /// A line that the program prints nests no deeper than [`DEPTH`], which
    /// the census holds for every leaf; nothing here stops a result made
    /// deeper than that.
    #[must_use]
    pub fn depth(&self) -> usize {
        nesting(&self.value())
    }

    /// Returns the output as its one line, with no line feed: no space between tokens, and no character raw that could end a line for some reader or steer a terminal.
    #[must_use]
    pub fn line(&self) -> String {
        shield(&self.value().to_string())
    }
}

/// Returns how deep `value` nests objects and lists: none for a value that is neither.
///
/// It walks with a list of its own, so that no depth stops it.
fn nesting(value: &Value) -> usize {
    let mut deepest = 0;
    let mut waiting = vec![(value, 1)];
    while let Some((value, level)) = waiting.pop() {
        match value {
            Value::Array(items) => {
                deepest = deepest.max(level);
                waiting.extend(items.iter().map(|item| (item, level + 1)));
            }
            Value::Object(fields) => {
                deepest = deepest.max(level);
                waiting.extend(fields.values().map(|field| (field, level + 1)));
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    deepest
}
