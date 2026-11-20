// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflow keeps of secrets: it reads none, and it gives the run's
//! own token to one step alone, the step of `ci-ok` that lists the run's
//! jobs. The tool that judges runs in the step after it, with no token.

use serde_json::Value;

use super::Found;
use crate::ci::REQUIRED;

/// The one value that gives a step the run's token.
const TOKEN: &str = "${{ github.token }}";

/// The variable that the one step takes the token in.
const VARIABLE: &str = "GH_TOKEN";

/// The spellings under which an expression reads a secret.
const SECRETS: [&str; 3] = ["secrets.", "secrets[", "tojson(secrets"];

/// The spellings under which an expression reads the run's token.
const TOKENS: [&str; 4] = [
    "github.token",
    "github['token']",
    "github[\"token\"]",
    "tojson(github)",
];

/// Finds each value of the workflow that reads a secret, each that reads the
/// run's token anywhere but in the `GH_TOKEN` of a step of `ci-ok`, or under
/// another spelling there, and each step of `ci-ok` after the first that
/// holds it.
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
            Value::String(text) => {
                let small = text.to_lowercase();
                if SECRETS.iter().any(|spelling| small.contains(spelling)) {
                    found.at(
                        "secrets",
                        "A value of the workflow reads a secret, and no job of this workflow holds one",
                        "Remove it; a job that needs a secret is no job of this workflow.",
                    );
                }
                if TOKENS.iter().any(|spelling| small.contains(spelling)) {
                    let listing = matches!(
                        place.as_slice(),
                        ["jobs", job, "steps", "", "env", variable]
                            if *job == REQUIRED && *variable == VARIABLE
                    );
                    if listing && text == TOKEN {
                        given += 1;
                        if given > 1 {
                            found.at(
                                "github.token",
                                &format!("The run's token is given to more than one step of `{REQUIRED}`"),
                                &format!("Give it to the step that lists the run's jobs alone, as `{VARIABLE}: {TOKEN}` in its `env`."),
                            );
                        }
                    } else {
                        let at: Vec<&str> = place
                            .iter()
                            .copied()
                            .filter(|part| !part.is_empty())
                            .collect();
                        found.at(
                            "github.token",
                            &format!("The run's token is read at `{}`, and not as `{VARIABLE}: {TOKEN}` in the one step of `{REQUIRED}` that lists the run's jobs", at.join(".")),
                            "Give it to that step alone; the tool that judges runs in a step with no token.",
                        );
                    }
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }
}
