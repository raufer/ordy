// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a record: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the output's schemas, and judges a
//! change to it as it judges theirs. No object of a record is closed.

use serde_json::{Value, json};

use crate::{BaseFrom, Edge, HopWord, Mode, RECORD_VERSION, State, Verdict};

/// The fields that a record's hop always holds: each of a hop's, its `line` among them, since every edge that a rule follows is read from an import statement, which keeps its line.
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

/// Returns the schema of a whole number that is not negative.
fn whole() -> Value {
    json!({ "type": "integer", "minimum": 0 })
}

/// Returns the schema of a bounded part, whose items stand under `key`, each of `item`'s schema.
pub(crate) fn shown(key: &str, item: &Value) -> Value {
    json!({
        "type": "object",
        "properties": {
            "count": { "type": "integer", "minimum": 0, "maximum": crate::SHOWN },
            "total": whole(),
            "truncated": { "type": "boolean" },
            key: { "type": "array", "items": item, "maxItems": crate::SHOWN }
        },
        "required": ["count", "total", "truncated", key]
    })
}

/// Returns the schema of a profile's bounded list, of files or of roots, whose items stand under `key`.
fn listed(key: &str, item: &Value) -> Value {
    json!({
        "type": "object",
        "properties": {
            "count": whole(),
            "total": whole(),
            "truncated": { "type": "boolean" },
            key: { "type": "array", "items": item }
        },
        "required": ["count", "total", "truncated", key]
    })
}

/// Returns the schema of a split: how many certain, how many possible.
fn split() -> Value {
    json!({
        "type": "object",
        "properties": { "certain": whole(), "possible": whole() },
        "required": ["certain", "possible"]
    })
}

/// Returns the schema of the head's profile in a few lines.
fn lines() -> Value {
    let files = listed("files", &text());
    let root = json!({
        "type": "object",
        "properties": {
            "folder": text(),
            "source": one_of(&["given", "stated", "inferred"]),
            "file": text()
        },
        "required": ["folder", "source"]
    });
    let cycles = json!({
        "type": "object",
        "properties": { "count": whole(), "largest": files },
        "required": ["count"]
    });
    json!({
        "description": "The head's profile in a few lines, each part in the shape that a profile gives it.",
        "type": "object",
        "properties": {
            "files": {
                "type": "object",
                "properties": { "source": whole(), "test": whole(), "through_links": whole() },
                "required": ["source", "test", "through_links"]
            },
            "roots": {
                "type": "object",
                "properties": { "used": listed("roots", &root) },
                "required": ["used"]
            },
            "imports": {
                "type": "object",
                "properties": {
                    "missing": {
                        "type": "object",
                        "properties": { "statements": whole(), "names": whole() },
                        "required": ["statements", "names"]
                    }
                },
                "required": ["missing"]
            },
            "cycles": {
                "type": "object",
                "properties": {
                    "when": { "const": "at-import" },
                    "count": whole(),
                    "largest": files,
                    "possible": cycles
                },
                "required": ["when", "count", "possible"]
            },
            "unread": {
                "type": "object",
                "properties": {
                    "not_admitted": files,
                    "capped": files,
                    "left_out": {
                        "type": "object",
                        "properties": { "environments": files },
                        "required": ["environments"]
                    }
                },
                "required": ["not_admitted", "capped", "left_out"]
            }
        },
        "required": ["files", "roots", "imports", "cycles", "unread"]
    })
}

/// Returns the schema of a value of one of `names`.
fn one_of(names: &[&str]) -> Value {
    json!({ "enum": names })
}

/// Returns the schema of a rule's record.
fn rule_schema(modes: &[&str], verdicts: &[&str]) -> Value {
    json!({
        "description": "A rule that the run was asked to judge, with its mode and its verdict.",
        "type": "object",
        "properties": {
            "id": text(),
            "mode": one_of(modes),
            "verdict": one_of(verdicts),
            "new": split(),
            "owed": split(),
            "paid": split(),
            "undecided": {
                "description": "The missing imports of the rule's subject that it leaves undecided, each counted once in `total` and under each reason that holds of it, with the files that install names.",
                "type": "object",
                "properties": {
                    "total": whole(),
                    "installed": whole(),
                    "caught": whole(),
                    "in_a_module": whole(),
                    "no_module_name": whole(),
                    "installers": shown("files", &text())
                },
                "required": ["total", "installed", "caught", "in_a_module", "no_module_name", "installers"]
            },
            "refused": text()
        },
        "required": ["id", "mode", "verdict"]
    })
}

/// Returns the schema of a base.
pub(crate) fn base_schema() -> Value {
    let froms: Vec<&str> = BaseFrom::ALL.iter().map(|from| from.name()).collect();
    json!({
        "description": "The base that the run compared its head with: the revision asked, where it came from, each merge base and whether the history is cut.",
        "type": "object",
        "properties": {
            "asked": text(),
            "from": one_of(&froms),
            "commits": { "type": "array", "items": text(), "minItems": 1 },
            "shallow": { "type": "boolean" }
        },
        "required": ["asked", "from", "commits", "shallow"]
    })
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
        "description": "What a run judged and what it found: its rules, each with its verdict, and its findings; for a check, its base, the configuration read, the owed and paid breaches bounded and the head's profile in a few lines. Version 0.",
        "type": "object",
        "properties": {
            "format_version": { "const": RECORD_VERSION },
            "producer": text(),
            "commit": text(),
            "working": { "const": true },
            "base": { "$ref": "#/$defs/Base" },
            "configuration": {
                "description": "The configuration that the run read: its file, and its table where it is one table of the file.",
                "type": "object",
                "properties": { "file": text(), "table": text() },
                "required": ["file"]
            },
            "rules": { "type": "array", "items": { "$ref": "#/$defs/Rule" } },
            "findings": { "type": "array", "items": { "$ref": "#/$defs/Finding" } },
            "owed": shown("findings", &json!({ "$ref": "#/$defs/Finding" })),
            "paid": shown("paid", &json!({
                "type": "object",
                "properties": { "code": text(), "fingerprint": { "type": "array", "items": text() } },
                "required": ["code", "fingerprint"]
            })),
            "profile": lines()
        },
        "required": ["format_version", "producer", "commit", "rules", "findings"],
        "$defs": {
            "Rule": rule_schema(&modes, &verdicts),
            "Base": base_schema(),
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
                    "cause": { "type": "array", "items": whole() },
                    "why": text(),
                    "fix": text(),
                    "fingerprint": { "type": "array", "items": text() },
                    "ignored_path": { "$ref": "#/$defs/IgnoredPath" }
                },
                "required": ["code", "mode", "verdict", "state", "message", "span", "chain", "fingerprint"]
            },
            "IgnoredPath": {
                "description": "Where the file of a missing import's missing part would stand, at a path that the repository's own ignore rules ignore, and the rule that ignores it.",
                "type": "object",
                "properties": { "path": text(), "file": text(), "line": line() },
                "required": ["path", "file", "line"]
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
