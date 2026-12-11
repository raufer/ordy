// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of `impact`'s result: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a
//! change to it as it judges theirs. No object of a result is closed.

use serde_json::{Value, json};

use super::result::{EVERYTHING, IMPACT_VERSION};
use crate::record::{base_schema, hop_schema, shown_schema};
use crate::{Edge, PROGRAM, TestedBy, UnnarrowedBy};

/// The committed JSON Schema of `impact`'s result, version 0, as its file holds it.
pub const IMPACT_SCHEMA: &str = include_str!("../../schemas/impact.v0.json");

/// The dialect that the schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text that is not empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of a whole number that is not negative.
fn whole() -> Value {
    json!({ "type": "integer", "minimum": 0 })
}

/// Returns the schema of a ground.
fn ground() -> Value {
    json!({
        "description": "A ground on which the decision is everything: its word, a sentence for a person, what would remove it, and the files that it is about, where it is about files.",
        "type": "object",
        "properties": {
            "by": { "enum": [UnnarrowedBy::Unparsed.name(), UnnarrowedBy::Unrecorded.name()] },
            "says": text(),
            "fix": text(),
            "paths": shown_schema("paths", &text())
        },
        "required": ["by", "says", "fix"]
    })
}

/// Returns the schema of a test that the change owes.
fn test() -> Value {
    let edges: Vec<&str> = Edge::ALL.iter().map(|edge| edge.name()).collect();
    json!({
        "description": "A test that the change owes: its path, whether the change touches it or it reaches a file by a chain, and the same in a sentence. A test that is reached holds whether each hop of its chain is certain, the file that the chain ends at and how many hops it has, and, where it was asked about, the chain.",
        "type": "object",
        "properties": {
            "path": text(),
            "by": { "enum": [TestedBy::Changed.name(), TestedBy::Reached.name()] },
            "certainty": { "enum": edges },
            "start": text(),
            "hops": whole(),
            "chain": { "type": "array", "items": { "$ref": "#/$defs/Hop" } },
            "says": text()
        },
        "required": ["path", "by", "says"]
    })
}

/// Returns the schema of a hop of a chain: a hop of `chain.v0`, save that
/// its `when` stands only where its edge has a hop word, as every edge of a
/// graph does (4.2 of `docs/spec/impact.md`).
fn hop() -> Value {
    let mut hop = hop_schema();
    if let Some(fields) = hop.as_object_mut() {
        fields.insert(
            "description".to_owned(),
            json!("One edge of a chain: the file it leaves and its line, the file or package it reaches, its certainty, its hop word where its edge has one, as every edge of a graph does, and its mechanism."),
        );
        fields.insert(
            "required".to_owned(),
            json!(["file", "imports", "edge", "mechanism"]),
        );
    }
    hop
}

/// Returns the JSON Schema of `impact`'s result, as the code states it.
#[must_use]
pub fn impact_schema() -> Value {
    let cause = json!({
        "description": "What pulls some tests owed: how many, and, where it is a file, as every cause of this version is, the file that their chains end at.",
        "type": "object",
        "properties": { "start": text(), "tests": { "type": "integer", "minimum": 1 } },
        "required": ["tests"]
    });
    json!({
        "$schema": DIALECT,
        "$id": format!("impact.v{IMPACT_VERSION}"),
        "title": "Impact",
        "description": "What `impact` returns: what wrote it, the head and the base of the change, why every test is to run, how many tests the head holds and how many the change can reach, those tests with why, the files that pull them, and the changed files that no test reaches. Version 0.",
        "type": "object",
        "properties": {
            "format_version": { "const": IMPACT_VERSION },
            "producer": { "type": "string", "pattern": format!("^{PROGRAM} [^ ]+$") },
            "commit": text(),
            "working": { "type": "boolean" },
            "base": base_schema(),
            "decision": { "enum": [EVERYTHING] },
            "grounds": {
                "description": "Each ground on which the decision is `everything`, one at least where it is.",
                "type": "array",
                "items": { "$ref": "#/$defs/Ground" }
            },
            "suite": {
                "description": "How many tests the suite holds, which in this version are the head's test modules, and how many of them the change owes, for any reason.",
                "type": "object",
                "properties": { "total": whole(), "owed": whole() },
                "required": ["total", "owed"]
            },
            "tests": shown_schema("tests", &json!({ "$ref": "#/$defs/Test" })),
            "causes": shown_schema("causes", &cause),
            "untested": shown_schema("files", &text())
        },
        "required": [
            "format_version", "producer", "commit", "working", "base", "decision", "grounds", "suite",
            "tests", "causes", "untested"
        ],
        "if": { "properties": { "decision": { "const": EVERYTHING } }, "required": ["decision"] },
        "then": { "properties": { "grounds": { "minItems": 1 } } },
        "$defs": {
            "Ground": ground(),
            "Test": test(),
            "Hop": hop()
        }
    })
}
