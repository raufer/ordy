// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a line of a recording: the file against what the code states, the page's table and example against the schema.

use serde_json::{Value, json};

use super::example::{EXAMPLE, planted};
use crate::{
    RECORDING_SCHEMA, RECORDING_VERSION, Recording, RecordingError, generated, recording_schema,
};

/// The page that states a recording, as the tree holds it.
const PAGE: &str = include_str!("../../../../../docs/spec/impact.md");

/// Returns whether `line` meets the committed schema.
fn meets(line: &str) -> bool {
    let schema: Value = serde_json::from_str(RECORDING_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator.is_valid(&serde_json::from_str(line).unwrap())
}

/// The committed schema of a line of a recording is what the code states, and carries version 0 in its name and its format.
///
/// Scenario: the recording's file is looked for among the files that the crate generates, by its path, and compared with the committed text.
///
/// Expected behavior:
/// - the version of a recording is `0`;
/// - the crate generates `schemas/recording.v0.json`, whose schema is the one the code states, and whose text is byte for byte the committed one;
/// - the schema names the dialect of 2020-12, states `recording.v0` as its `$id`, and holds the first line's `format_version` to the constant `0`.
#[test]
fn the_committed_schema_of_a_recording_is_what_the_code_states_and_carries_version_0() {
    let files = generated();

    let file = files
        .iter()
        .find(|file| file.path == "schemas/recording.v0.json")
        .unwrap();
    let schema: Value = serde_json::from_str(RECORDING_SCHEMA).unwrap();
    assert_eq!(RECORDING_VERSION, 0);
    assert_eq!(file.schema, Some(recording_schema()));
    assert_eq!(file.text, RECORDING_SCHEMA);
    assert_eq!(
        (
            &schema["$schema"],
            &schema["$id"],
            &schema["$defs"]["Head"]["properties"]["format_version"]
        ),
        (
            &json!("https://json-schema.org/draft/2020-12/schema"),
            &json!("recording.v0"),
            &json!({ "const": 0 })
        )
    );
}

/// The page's example is the one the tests read, and each of its lines meets the committed schema.
///
/// Scenario: the page is read for the lines of the `json` block of 6.5, each without its indent, and each line is given to the validator.
///
/// Expected behavior:
/// - the page's lines, each ended by a line feed, are exactly the example;
/// - each of the five lines meets the committed schema.
#[test]
fn the_page_s_example_is_the_tests_and_each_line_meets_the_schema() {
    let block = PAGE
        .split("listed the whole tree:\n\n   ```json\n")
        .nth(1)
        .and_then(|rest| rest.split("   ```").next())
        .unwrap_or_default();
    let lines: String = block
        .lines()
        .flat_map(|line| [line.trim_start(), "\n"])
        .collect();

    assert_eq!(lines, EXAMPLE);
    assert_eq!(EXAMPLE.lines().filter(|line| meets(line)).count(), 5);
}

/// The schema gives the first line the fields of the page's table, an actor its four keys, and a path's line its path and the four uses.
///
/// Scenario: the page's table of 6.2 is read for its fields, in their order, and compared with the first line's required fields; the actor's alternatives and the path line's properties are read.
///
/// Expected behavior:
/// - the table's fields and the first line's required fields are `format_version`, `producer`, `name`, `commit`, `whole` and `actors`;
/// - an actor holds one of the keys `test`, `folder`, `file` and `run`;
/// - a path's line has the properties `path`, `opened`, `loaded`, `listed` and `checked`, and requires `path` alone.
#[test]
fn the_schema_gives_each_line_the_fields_of_the_page() {
    let schema = recording_schema();
    let section = PAGE.split("## 6. A recording").nth(1).unwrap_or_default();
    let fields: Vec<String> = section
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("| `"))
        .filter_map(|rest| rest.split('`').next())
        .map(str::to_owned)
        .collect();
    let keys: Vec<&Value> = schema["$defs"]["Actor"]["anyOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|actor| &actor["required"][0])
        .collect();
    let mut properties: Vec<&String> = schema["$defs"]["Path"]["properties"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    properties.sort();

    let head = [
        "format_version",
        "producer",
        "name",
        "commit",
        "whole",
        "actors",
    ];
    assert_eq!(fields, head);
    assert_eq!(schema["$defs"]["Head"]["required"], json!(head));
    assert_eq!(
        keys,
        [
            &json!("test"),
            &json!("folder"),
            &json!("file"),
            &json!("run")
        ]
    );
    assert_eq!(
        properties,
        ["checked", "listed", "loaded", "opened", "path"]
    );
    assert_eq!(schema["$defs"]["Path"]["required"], json!(["path"]));
}

/// No object of a recording is closed in the schema, so a field that a reader does not know meets it.
///
/// Scenario: every object of the schema is looked through for `additionalProperties` and `unevaluatedProperties`; the example's first line and its second, each with a field `seen` added, are given to the validator.
///
/// Expected behavior:
/// - no object of the schema closes itself;
/// - both lines meet the schema.
#[test]
fn no_object_of_a_recording_is_closed_in_the_schema() {
    let text = recording_schema().to_string();
    let first = planted(1, |value| value["seen"] = json!(1));
    let second = planted(2, |value| value["seen"] = json!(1));

    assert!(!text.contains("additionalProperties") && !text.contains("unevaluatedProperties"));
    assert!(meets(first.lines().next().unwrap_or_default()));
    assert!(meets(second.lines().nth(1).unwrap_or_default()));
}

/// A line that the reader refuses for its version or a field fails the schema, and one that writes its version `0.0` meets the schema while the reader refuses it.
///
/// Scenario: the first line is given with `format_version` 1, with `whole` as `"yes"`, and with `format_version` written `0.0`; the second line with `opened` as `[-1]`.
///
/// Expected behavior:
/// - the version 1, `whole` and `opened` lines each fail the schema;
/// - the line that writes `0.0` meets the schema, and the reader refuses it for its version, `0.0`.
#[test]
fn a_line_refused_for_its_version_or_a_field_fails_the_schema_but_0_0_meets_it() {
    let line = |text: &str, at: usize| text.lines().nth(at).unwrap_or_default().to_owned();
    let version = line(&planted(1, |value| value["format_version"] = json!(1)), 0);
    let whole = line(&planted(1, |value| value["whole"] = json!("yes")), 0);
    let opened = line(&planted(2, |value| value["opened"] = json!([-1])), 1);
    let spelled = EXAMPLE.replacen("\"format_version\":0", "\"format_version\":0.0", 1);

    assert!(!meets(&version) && !meets(&whole) && !meets(&opened));
    assert!(meets(&line(&spelled, 0)));
    assert_eq!(
        Recording::read(spelled.as_bytes()).err(),
        Some(RecordingError::UnknownVersion("0.0".to_owned()))
    );
}
