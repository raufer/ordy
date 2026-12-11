// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of what `check` returns in the compatible reading: what the code states, and the text that the repository commits.
//!
//! `cargo xtask gen` writes it beside the other schemas, and judges a change
//! to it as it judges theirs. No object of it is closed.

use serde_json::{Value, json};

use super::result::COMPATIBLE_VERSION;
use crate::PROGRAM;
use crate::profile::revision_schema;

/// The committed JSON Schema of `check`'s result in the compatible reading, version 0, as its file holds it.
pub const COMPATIBLE_SCHEMA: &str = include_str!("../../schemas/compatible.v0.json");

/// The dialect that the schemas are written in.
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the schema of a text that is not empty.
fn text() -> Value {
    json!({ "type": "string", "minLength": 1 })
}

/// Returns the schema of a count.
fn count() -> Value {
    json!({ "type": "integer", "minimum": 0 })
}

/// Returns the schema of a list of texts.
fn texts() -> Value {
    json!({ "type": "array", "items": text() })
}

/// Returns the JSON Schema of `check`'s result in the compatible reading, as the code states it.
#[must_use]
pub fn compatible_schema() -> Value {
    json!({
        "$schema": DIALECT,
        "$id": format!("compatible.v{COMPATIBLE_VERSION}"),
        "title": "Compatible",
        "description": "What `check` returns in the compatible reading: what wrote it, which state of the files it read, the file of import-linter's contracts that it read, how many files and dependencies the graph holds, how many contracts are kept, broken and not judged, each contract with its verdict, its pairs and their chains, the imports nominated to break its cycles, the children of its containers that no layer declares and how many imports its ignored imports left out, and each id given twice. Version 0.",
        "type": "object",
        "properties": {
            "format_version": { "const": COMPATIBLE_VERSION },
            "producer": { "type": "string", "pattern": format!("^{PROGRAM} [^ ]+$") },
            "revision": { "$ref": "#/$defs/Revision" },
            "file": text(),
            "files": count(),
            "dependencies": count(),
            "kept": count(),
            "broken": count(),
            "not_judged": count(),
            "contracts": { "type": "array", "items": { "$ref": "#/$defs/Contract" } },
            "twice": texts()
        },
        "required": ["format_version", "producer", "revision", "file", "files", "dependencies", "kept", "broken", "not_judged", "contracts", "twice"],
        "$defs": {
            "Revision": revision_schema(),
            "Contract": {
                "description": "A contract as it was judged: its id, its name, its type, its verdict and why it was not judged where it was not, how many imports its ignored imports left out, its warnings, its pairs, its nominated imports and, where it is an exhaustive `layers` contract, each child of its containers that no layer declares, in the order of their names.",
                "type": "object",
                "properties": {
                    "id": text(),
                    "name": text(),
                    "type": { "type": "string" },
                    "verdict": { "enum": ["kept", "broken", "not_judged"] },
                    "why": text(),
                    "ignored": count(),
                    "warnings": texts(),
                    "pairs": { "type": "array", "items": { "$ref": "#/$defs/Pair" } },
                    "cycles": { "type": "array", "items": { "$ref": "#/$defs/Cycle" } },
                    "undeclared": texts()
                },
                "required": ["id", "name", "type", "verdict", "ignored", "warnings", "pairs", "cycles", "undeclared"]
            },
            "Pair": {
                "description": "A pair of modules that breaks the contract, importer then imported, with its chains as modules in order: for each file of the one and each file of the other, or the external package that it is, that a route joins with no step in either, the shortest such route, so that each chain names one place where the boundary is crossed.",
                "type": "object",
                "properties": {
                    "importer": text(),
                    "imported": text(),
                    "chains": { "type": "array", "items": { "type": "array", "items": text(), "minItems": 2 } }
                },
                "required": ["importer", "imported", "chains"]
            },
            "Cycle": {
                "description": "The imports nominated to break a cycle among a package's children: the package, the importing child, the imported child, and each import between them, importing module then imported module.",
                "type": "object",
                "properties": {
                    "package": text(),
                    "importer": text(),
                    "imported": text(),
                    "imports": {
                        "type": "array",
                        "items": { "type": "array", "items": text(), "minItems": 2, "maxItems": 2 }
                    }
                },
                "required": ["package", "importer", "imported", "imports"]
            }
        }
    })
}
