// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflow keeps of secrets: no expression reads one, and the
//! run's own token is given to one step alone, the step of `ci-ok` that
//! lists the run's jobs. The tool that judges runs in the step after it,
//! with no token.
//!
//! An expression is judged with its white space taken out and its case
//! folded, since GitHub reads `toJSON( Secrets )` as `tojson(secrets)`. The
//! word `secrets` is refused in any expression. Of `github`, an expression
//! reads only the properties of [`READ`]; the context whole, any other
//! property, and the token anywhere but in the one step, are each a
//! finding. An expression is what stands between `${{` and `}}`, and the
//! whole of an `if`, which GitHub reads as one without them.

use serde_json::Value;

use super::Found;
use crate::ci::REQUIRED;
use crate::stages::quoted;

/// The one value that gives a step the run's token.
const TOKEN: &str = "${{ github.token }}";

/// The variable that the one step takes the token in.
const VARIABLE: &str = "GH_TOKEN";

/// The properties of `github` that an expression of the workflow may read.
const READ: [&str; 5] = ["event", "event_name", "ref", "sha", "workflow"];

/// Finds each value of the workflow whose expressions read a secret, the
/// run's token outside the one step, or a part of `github` that the workflow
/// does not read.
pub(super) fn held(found: &mut Found<'_>, document: &Value) {
    let mut given = 0;
    let mut values: Vec<(Vec<&str>, &Value)> = vec![(Vec::new(), document)];
    while let Some((place, value)) = values.pop() {
        match value {
            Value::Object(map) => {
                for (key, inner) in map {
                    let mut within = place.clone();
                    within.push(key.as_str());
                    values.push((within, inner));
                }
            }
            Value::Array(items) => {
                for inner in items {
                    let mut within = place.clone();
                    within.push("");
                    values.push((within, inner));
                }
            }
            Value::String(text) => judge(found, &place, text, &mut given),
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }
}

/// Judges the expressions of one value, `text`, at `place`; `given` counts
/// the steps that hold the token as the one step does.
fn judge(found: &mut Found<'_>, place: &[&str], text: &str, given: &mut usize) {
    let at: Vec<&str> = place
        .iter()
        .copied()
        .filter(|part| !part.is_empty())
        .collect();
    let at = at.join(".");
    let listing = matches!(
        place,
        ["jobs", job, "steps", "", "env", variable] if *job == REQUIRED && *variable == VARIABLE
    );
    let read = if place.last() == Some(&"if") {
        Read::Whole
    } else {
        Read::Braces
    };
    for expression in expressions(text, read) {
        if expression.contains("secrets") {
            found.at(
                "secrets",
                &format!(
                    "An expression at `{at}` reads a secret, and no job of this workflow holds one"
                ),
                "Remove it; a job that needs a secret is no job of this workflow.",
            );
        }
        for (start, _) in expression.match_indices("github") {
            let rest = expression.get(start + "github".len()..).unwrap_or_default();
            let property: String = rest
                .strip_prefix('.')
                .unwrap_or_default()
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if READ.contains(&property.as_str()) {
                continue;
            }
            if property == "token" && listing && text == TOKEN {
                *given += 1;
                if *given > 1 {
                    found.at(
                        "github.token",
                        &format!("The run's token is given to more than one step of `{REQUIRED}`"),
                        &format!("Give it to the step that lists the run's jobs alone, as `{VARIABLE}: {TOKEN}` in its `env`."),
                    );
                }
            } else if property == "token" {
                found.at(
                    "github.token",
                    &format!("The run's token is read at `{at}`, and not as `{VARIABLE}: {TOKEN}` in the one step of `{REQUIRED}` that lists the run's jobs"),
                    "Give it to that step alone; the tool that judges runs in a step with no token.",
                );
            } else {
                found.at(
                    "github",
                    &format!("An expression at `{at}` reads `github` whole, or a part of it that this workflow does not read, and the run's token is a part of `github`"),
                    &format!("Read only {} of `github`.", quoted(&READ)),
                );
            }
        }
    }
}

/// Names where the expressions of a value are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    /// Between each `${{` and the `}}` after it.
    Braces,
    /// The whole value: the value of an `if`.
    Whole,
}

/// Returns the expressions of `text`, each with its white space taken out
/// and its case folded: what stands between each `${{` and the `}}` after
/// it, or to the end where none follows; or, for the value of an `if`, the
/// whole of it.
fn expressions(text: &str, read: Read) -> Vec<String> {
    let small: String = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();
    match read {
        Read::Whole => vec![small],
        Read::Braces => small
            .split("${{")
            .skip(1)
            .map(|after| after.split("}}").next().unwrap_or_default().to_owned())
            .collect(),
    }
}

#[cfg(test)]
mod tests;
