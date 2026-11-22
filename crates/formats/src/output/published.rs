// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges the formats that a folder of schemas publishes against those of the committed folder, each by the format that its schema states.
//!
//! A schema is the format that its `$id` names, such as `output.v1`, or else
//! the name of its file without `.json`, as a schema written before it
//! stated an `$id` is named, wherever it stands. Each format of the
//! committed folder is judged against every new schema that states it, by
//! [`crate::breaks`]; an `$id` dropped where the file's name gives the same
//! format is no break. A format that the committed schemas publish and the
//! new ones do not is a break, since a reader of it loses it, unless its
//! removal is declared; a format that only the new ones publish, as a next
//! version beside the one before, is held to nothing.

use serde_json::Value;

use crate::breaks;

/// Returns the format that the schema of the file `name` states.
pub(crate) fn format_of<'a>(name: &'a str, schema: &'a Value) -> &'a str {
    schema
        .get("$id")
        .and_then(Value::as_str)
        .unwrap_or_else(|| stem(name))
}

/// Returns the name of the file at `path`, without its folders and its ending `.json`.
fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(".json").unwrap_or(name)
}

/// Returns how `now`, the schema of the file at `path`, breaks a reader of
/// `was`, as [`crate::breaks`] judges them, save that an `$id` that `now`
/// drops is no break where the file's name gives the format that it named.
pub(crate) fn judged(path: &str, was: &Value, now: &Value) -> Vec<String> {
    match (was.get("$id").and_then(Value::as_str), now.get("$id")) {
        (Some(format), None) if format == stem(path) => {
            let mut was = was.clone();
            if let Some(keywords) = was.as_object_mut() {
                keywords.remove("$id");
            }
            breaks(&was, now)
        }
        _ => breaks(was, now),
    }
}

/// Returns each break of a reader of the formats that `committed` publishes,
/// each schema given with the name of its file, against those that `now`
/// publishes, as the name of the file to tell it at and the clause: each
/// committed format is judged against every schema of `now` that states the
/// same format, wherever it stands, and one that `now` does not publish is
/// a break at its committed file's name, unless `retired` names it, a
/// format whose removal the change declares.
#[must_use]
pub fn published(
    committed: &[(String, Value)],
    now: &[(String, Value)],
    retired: &[String],
) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (name, was) in committed {
        let format = format_of(name, was);
        let claimants: Vec<&(String, Value)> = now
            .iter()
            .filter(|(other, schema)| format_of(other, schema) == format)
            .collect();
        if claimants.is_empty() && !retired.iter().any(|gone| gone == format) {
            found.push((
                name.clone(),
                format!("the format `{format}`, which the committed schemas publish, is no longer published, and a reader of it loses it"),
            ));
        }
        for (other, schema) in claimants {
            found.extend(
                judged(other, was, schema)
                    .into_iter()
                    .map(|how| (other.clone(), how)),
            );
        }
    }
    found
}
