// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a record: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the output's schemas, and judges a
//! change to it as it judges theirs. No object of a record is closed.

use serde_json::{Value, json};

use crate::{Edge, Mode, RECORD_VERSION, State, Verdict};

/// The committed JSON Schema of a record, version 0, as its file holds it.
pub const RECORD_SCHEMA: &str = include_str!("../../schemas/record.v0.json");

/// The dialect that the record's schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text, which is never empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of a whole number from 1.
fn line() -> Value {
    json!({ "type": "integer", "minimum": 1 })
}

/// Returns the schema of a value of one of `names`.
fn one_of(names: &[&str]) -> Value {
    json!({ "enum": names })
}

/// Returns the JSON Schema of a record, version 0.
#[must_use]
pub fn record_schema() -> Value {
    let modes: Vec<&str> = Mode::ALL.iter().map(|mode| mode.name()).collect();
    let verdicts: Vec<&str> = Verdict::ALL.iter().map(|verdict| verdict.name()).collect();
    let states: Vec<&str> = State::ALL.iter().map(|state| state.name()).collect();
    let edges: Vec<&str> = Edge::ALL.iter().map(|edge| edge.name()).collect();
    json!({
        "$schema": DIALECT,
        "$id": format!("record.v{RECORD_VERSION}"),
        "title": "Record",
        "description": "What a run judged and what it found: its rules, each with its verdict, and its findings. Version 0.",
        "type": "object",
        "properties": {
            "format_version": { "const": RECORD_VERSION },
            "producer": text(),
            "commit": text(),
            "base": text(),
            "rules": { "type": "array", "items": { "$ref": "#/$defs/Rule" } },
            "findings": { "type": "array", "items": { "$ref": "#/$defs/Finding" } }
        },
        "required": ["format_version", "producer", "commit", "rules", "findings"],
        "$defs": {
            "Rule": {
                "description": "A rule that the run was asked to judge, with its mode and its verdict.",
                "type": "object",
                "properties": {
                    "id": text(),
                    "mode": one_of(&modes),
                    "verdict": one_of(&verdicts)
                },
                "required": ["id", "mode", "verdict"]
            },
            "Finding": {
                "description": "A breach that the run found, as one diagnostic.",
                "type": "object",
                "properties": {
                    "code": text(),
                    "mode": one_of(&modes),
                    "verdict": one_of(&[Verdict::Broken.name(), Verdict::PossiblyBroken.name()]),
                    "state": one_of(&states),
                    "message": text(),
                    "span": { "$ref": "#/$defs/Span" },
                    "chain": { "type": "array", "items": { "$ref": "#/$defs/Hop" } },
                    "why": text(),
                    "fix": text(),
                    "fingerprint": { "type": "array", "items": text() }
                },
                "required": ["code", "mode", "verdict", "state", "message", "span", "chain", "fingerprint"]
            },
            "Span": {
                "description": "Where the author acts: a file and a line of it.",
                "type": "object",
                "properties": { "file": text(), "line": line() },
                "required": ["file", "line"]
            },
            "Hop": {
                "description": "One edge of a chain.",
                "type": "object",
                "properties": {
                    "file": text(),
                    "line": line(),
                    "imports": text(),
                    "edge": one_of(&edges)
                },
                "required": ["file", "line", "imports", "edge"]
            }
        }
    })
}
