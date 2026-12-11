// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a line of a recording: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a
//! change to it as it judges theirs. A line is the first line or a path's;
//! no object of either is closed, and what section 6 of the page asks
//! across lines, and of an actor's one key, is the reader's alone.

use serde_json::{Value, json};

use super::recorded::{RECORDING_VERSION, Use};

/// The committed JSON Schema of a line of a recording, version 0, as its file holds it.
pub const RECORDING_SCHEMA: &str = include_str!("../../schemas/recording.v0.json");

/// The dialect that the schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text, which is never empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of an actor that names a path by `key`.
fn named(key: &str, says: &str) -> Value {
    json!({
        "description": says,
        "type": "object",
        "properties": { key: text() },
        "required": [key]
    })
}

/// Returns the JSON Schema of a line of a recording, version 0.
#[must_use]
pub fn recording_schema() -> Value {
    let places = json!({ "type": "array", "items": { "type": "integer", "minimum": 0 } });
    let uses: serde_json::Map<String, Value> = Use::ALL
        .iter()
        .map(|used| (used.name().to_owned(), places.clone()))
        .chain([("path".to_owned(), text())])
        .collect();
    json!({
        "$schema": DIALECT,
        "$id": format!("recording.v{RECORDING_VERSION}"),
        "title": "Recording",
        "description": "A line of a recording of a run: the first says what was recorded and who acted, each later one what a path was used for and by whom. Version 0.",
        "anyOf": [{ "$ref": "#/$defs/Head" }, { "$ref": "#/$defs/Path" }],
        "$defs": {
            "Head": {
                "description": "The first line: the run that was recorded, and its actors.",
                "type": "object",
                "properties": {
                    "format_version": { "const": RECORDING_VERSION },
                    "producer": text(),
                    "name": text(),
                    "commit": text(),
                    "whole": { "type": "boolean" },
                    "actors": { "type": "array", "items": { "$ref": "#/$defs/Actor" } }
                },
                "required": ["format_version", "producer", "name", "commit", "whole", "actors"]
            },
            "Actor": {
                "description": "Who made a use: a test, a folder being collected, a file of the codebase, or the run as a whole.",
                "anyOf": [
                    named("test", "A test, by its path."),
                    named("folder", "A folder whose tests were being collected, by its path."),
                    named("file", "A file of the codebase, by its path."),
                    {
                        "description": "The run as a whole.",
                        "type": "object",
                        "properties": { "run": { "const": true } },
                        "required": ["run"]
                    }
                ]
            },
            "Path": {
                "description": "A path, or `**` for the whole tree, and for each use the places among the actors of those that made it.",
                "type": "object",
                "properties": uses,
                "required": ["path"]
            }
        }
    })
}
