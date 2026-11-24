// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a profile: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the output's schemas, and judges a
//! change to it as it judges theirs. No object of a profile is closed.

use serde_json::{Value, json};

use super::listed::LISTED;
use super::result::{PROFILE_VERSION, Revision, WHEN};
use crate::PROGRAM;

/// The committed JSON Schema of a profile, version 0, as its file holds it.
pub const PROFILE_SCHEMA: &str = include_str!("../../schemas/profile.v0.json");

/// The dialect that the profile's schema is written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a whole number from `least`.
fn from(least: u64) -> Value {
    json!({ "type": "integer", "minimum": least })
}

/// Returns the schema of the files that a part names: how many paths it names, how many files there are in all, `least` or more, whether there are more than it names, and the paths.
fn listed(described: &str, least: u64) -> Value {
    json!({
        "description": described,
        "type": "object",
        "properties": {
            "count": { "type": "integer", "minimum": 0, "maximum": LISTED },
            "total": from(least),
            "truncated": { "type": "boolean" },
            "files": {
                "type": "array",
                "items": { "type": "string", "minLength": 1 },
                "maxItems": LISTED
            }
        },
        "required": ["count", "total", "truncated", "files"]
    })
}

/// Returns the schema of an object whose one key is `key`, which holds an object with the texts `required`.
fn keyed(key: &str, required: &[&str]) -> Value {
    let properties: serde_json::Map<String, Value> = required
        .iter()
        .map(|name| {
            (
                (*name).to_owned(),
                json!({ "type": "string", "minLength": 1 }),
            )
        })
        .collect();
    json!({
        "type": "object",
        "properties": {
            key: { "type": "object", "properties": properties, "required": required }
        },
        "required": [key]
    })
}

/// Returns the JSON Schema of a profile, version 0.
#[must_use]
pub fn profile_schema() -> Value {
    json!({
        "$schema": DIALECT,
        "$id": format!("profile.v{PROFILE_VERSION}"),
        "title": "Profile",
        "description": "What `profile` returns: what wrote it, which state of the files it read, how many files of each kind a codebase's graph holds, its cycles at import with the largest of them, and what was not read. Version 0.",
        "type": "object",
        "properties": {
            "format_version": { "const": PROFILE_VERSION },
            "producer": { "type": "string", "pattern": format!("^{PROGRAM} [^ ]+$") },
            "revision": { "$ref": "#/$defs/Revision" },
            "files": { "$ref": "#/$defs/Files" },
            "cycles": { "$ref": "#/$defs/Cycles" },
            "unread": { "$ref": "#/$defs/Unread" }
        },
        "required": ["format_version", "producer", "revision", "files", "cycles", "unread"],
        "$defs": {
            "Revision": {
                "description": "Which state of the files was read, under the one key that names it: a revision that a history holds, by its id, or the files as they stand in a folder.",
                "oneOf": [keyed(Revision::FIXED, &["id"]), keyed(Revision::WORKING, &[])],
                "not": { "required": [Revision::FIXED, Revision::WORKING] }
            },
            "Files": {
                "description": "How many files of each kind the graph holds.",
                "type": "object",
                "properties": { "source": from(0), "test": from(0) },
                "required": ["source", "test"]
            },
            "Cycles": {
                "description": "The graph's cycles at import: the point that they follow the edges up to, how many there are, and the largest when there is one.",
                "type": "object",
                "properties": {
                    "when": { "const": WHEN },
                    "count": from(0),
                    "largest": { "$ref": "#/$defs/Largest" }
                },
                "required": ["when", "count"],
                "if": { "properties": { "count": { "const": 0 } } },
                "then": { "not": { "required": ["largest"] } },
                "else": { "required": ["largest"] }
            },
            "Largest": listed(
                "The largest cycle: how many of its files are named, how many it holds, and its first files in the order of their paths.",
                2
            ),
            "Unread": {
                "description": "What was not read: the files that the grammar does not admit, the files of which a part was left out at a cap, how many imports are missing, what the tree holds and the codebase leaves out, and the `pyproject.toml` of each project that states its layout in a form that is not read.",
                "type": "object",
                "properties": {
                    "not_admitted": { "$ref": "#/$defs/Listed" },
                    "capped": { "$ref": "#/$defs/Listed" },
                    "missing_imports": from(0),
                    "left_out": { "$ref": "#/$defs/LeftOut" },
                    "stated_roots": { "$ref": "#/$defs/Statements" }
                },
                "required": ["not_admitted", "capped", "missing_imports", "left_out", "stated_roots"]
            },
            "LeftOut": {
                "description": "What the tree holds and the codebase leaves out: its links, its nested trees, and its files whose name ends in `.py` and whose path is no text.",
                "type": "object",
                "properties": {
                    "links": { "$ref": "#/$defs/Entries" },
                    "nested": { "$ref": "#/$defs/Entries" },
                    "not_text": { "$ref": "#/$defs/Entries" }
                },
                "required": ["links", "nested", "not_text"]
            },
            "Entries": listed(
                "Entries of the tree that the codebase leaves out: how many are named, how many there are, and the first of them in the order of their written paths.",
                0
            ),
            "Statements": listed(
                "The `pyproject.toml` of each project whose file states its layout in a form that is not read: how many are named, how many there are, and the first of them in the order of their paths.",
                0
            ),
            "Listed": listed(
                "Files that were not read whole: how many are named, how many there are, and the first of them in the order of their paths.",
                0
            )
        }
    })
}
