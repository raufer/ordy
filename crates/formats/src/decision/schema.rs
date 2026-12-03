// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a decision's record: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a
//! change to it as it judges theirs. No object of a decision's record is
//! closed, and what 9.4 of the page asks across fields is the reader's
//! alone.

use serde_json::{Value, json};

use crate::{DECISION_VERSION, TestedBy, UnnarrowedBy};

/// The committed JSON Schema of a decision's record, version 0, as its file holds it.
pub const DECISION_SCHEMA: &str = include_str!("../../schemas/decision.v0.json");

/// The dialect that the schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text, which is never empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the JSON Schema of a decision's record, version 0.
#[must_use]
pub fn decision_schema() -> Value {
    let tested: Vec<&str> = TestedBy::ALL.iter().map(|by| by.name()).collect();
    let unnarrowed: Vec<&str> = UnnarrowedBy::ALL.iter().map(|by| by.name()).collect();
    json!({
        "$schema": DIALECT,
        "$id": format!("decision.v{DECISION_VERSION}"),
        "title": "Decision",
        "description": "What a run answers of one change: the change, the recording it was given, and the test files that the change owes, or every test with why. Version 0.",
        "type": "object",
        "properties": {
            "format_version": { "const": DECISION_VERSION },
            "producer": text(),
            "base": text(),
            "commit": text(),
            "changed": { "type": "array", "items": text() },
            "recording": text(),
            "decision": { "enum": ["narrowed", "everything"] },
            "tests": { "type": "array", "items": { "$ref": "#/$defs/Test" } },
            "reasons": { "type": "array", "items": { "$ref": "#/$defs/Reason" } }
        },
        "required": ["format_version", "producer", "base", "commit", "changed", "decision"],
        "$defs": {
            "Test": {
                "description": "A test file that the change owes, with why.",
                "type": "object",
                "properties": {
                    "path": text(),
                    "by": { "enum": tested },
                    "says": text()
                },
                "required": ["path", "by", "says"]
            },
            "Reason": {
                "description": "Why the decision could not be narrowed.",
                "type": "object",
                "properties": {
                    "by": { "enum": unnarrowed },
                    "says": text()
                },
                "required": ["by", "says"]
            }
        }
    })
}
