// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a record: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the output's schemas, and judges a
//! change to it as it judges theirs. No object of a record is closed.

use serde_json::{Value, json};

use crate::{Edge, HopWord, Mode, RECORD_VERSION, State, Verdict};

/// The fields that a record's hop always holds: each of a hop's, its `line` among them, since every edge read from a codebase keeps its line.
pub(crate) const LINED: [&str; 6] = ["file", "line", "imports", "edge", "when", "mechanism"];

/// Returns the schema of one edge of a chain, as a record and an answer to `why` write it, with the fields `required`.
pub(crate) fn hop_schema(required: &[&str]) -> Value {
    let edges: Vec<&str> = Edge::ALL.iter().map(|edge| edge.name()).collect();
    let words: Vec<&str> = HopWord::ALL.iter().map(|word| word.name()).collect();
    json!({
        "description": "One edge of a chain: the file it leaves and its line, the file or package it reaches, its certainty, its hop word and its mechanism.",
        "type": "object",
        "properties": {
            "file": text(),
            "line": line(),
            "imports": text(),
            "edge": one_of(&edges),
            "when": one_of(&words),
            "mechanism": text()
        },
        "required": required
    })
}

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
            "Hop": hop_schema(&LINED)
        }
    })
}
