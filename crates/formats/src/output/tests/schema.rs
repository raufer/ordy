// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schemas and the registry as data: each file against what the code states.

use serde_json::{Map, Value, json};

use crate::{
    DESCRIPTION_SCHEMA, Description, Effect, FORMAT_VERSION, Leaf, OUTPUT_SCHEMA, REGISTRY, Reason,
    Tree, TreeEntry, TreeOption, generated,
};

/// Returns a leaf with one example and one refusal, as a description gives it.
fn leaf() -> Leaf {
    Leaf {
        path: "graph reach".to_owned(),
        description: "A stand-in leaf.".to_owned(),
        template: "importa graph reach <name>".to_owned(),
        parameters: Map::new(),
        result: Map::new(),
        examples: vec!["importa graph reach a".to_owned()],
        effect: Effect::Read,
        errors: vec![Reason::UnknownOption],
    }
}

/// Returns whether `described` meets the committed schema of a description.
fn meets_the_schema(described: &Value) -> bool {
    let schema: Value = serde_json::from_str(DESCRIPTION_SCHEMA).unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .is_valid(described)
}

/// Each committed file is what the code states, and carries the format's version in its name.
///
/// Scenario: the files that the crate generates are listed, and each text is compared with the committed text of the same file.
///
/// Expected behavior:
/// - the files are `schemas/output.v1.json`, `schemas/description.v1.json` and `registry.v1.json`, the number being the format's version, `1`;
/// - each committed text is byte for byte the text that the code states, so that a file edited by hand fails here.
#[test]
fn each_committed_file_is_what_the_code_states_and_carries_the_version_in_its_name() {
    let files = generated();

    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(FORMAT_VERSION, 1);
    assert_eq!(
        paths,
        [
            "schemas/output.v1.json",
            "schemas/description.v1.json",
            "registry.v1.json"
        ]
    );
    let committed = [OUTPUT_SCHEMA, DESCRIPTION_SCHEMA, REGISTRY];
    for (file, committed) in files.iter().zip(committed) {
        assert_eq!(file.text, committed, "{}", file.path);
    }
}

/// Each committed schema is a JSON Schema that a validator takes.
///
/// Scenario: the two committed schemas are given to the validator.
///
/// Expected behavior:
/// - each is JSON, names the dialect of 2020-12, and is taken as a schema.
#[test]
fn each_committed_schema_is_a_json_schema_that_a_validator_takes() {
    for committed in [OUTPUT_SCHEMA, DESCRIPTION_SCHEMA] {
        let schema: Value = serde_json::from_str(committed).unwrap();

        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert!(jsonschema::validator_for(&schema).is_ok());
    }
}

/// The tree is described under `tree`, with its leaves and the options that every command takes.
///
/// Scenario: a tree of one leaf and one option is described.
///
/// Expected behavior:
/// - the value is one object whose one key is `tree`, holding `leaves` and `options`, each entry with its two fields in order;
/// - the value meets the committed schema of a description.
#[test]
fn the_tree_is_described_under_tree_with_its_leaves_and_options() {
    let described = Description::Tree(Tree {
        leaves: vec![TreeEntry {
            path: "describe".to_owned(),
            description: "Describes.".to_owned(),
        }],
        options: vec![TreeOption {
            name: "--human".to_owned(),
            description: "Renders.".to_owned(),
        }],
    })
    .value();

    assert_eq!(
        described.to_string(),
        r#"{"tree":{"leaves":[{"path":"describe","description":"Describes."}],"options":[{"name":"--human","description":"Renders."}]}}"#
    );
    assert!(meets_the_schema(&described));
}

/// A leaf is described under `leaf`, with the eight fields of the page, and each refusal with its code, its exit class and its fix.
///
/// Scenario: a stand-in leaf that reads and lists the refusal `unknown_option` is described.
///
/// Expected behavior:
/// - the value is one object whose one key is `leaf`, holding `path`, `description`, `template`, `parameters`, `result`, `examples`, `effect` and `errors`, in that order;
/// - the refusal is written with `reason`, `code`, `exit_class` and `fix`, from the registry;
/// - the value meets the committed schema, and the same leaf with an effect that is none of the three does not.
#[test]
fn a_leaf_is_described_under_leaf_with_the_fields_of_the_page() {
    let described = Description::Leaf(Box::new(leaf())).value();

    assert_eq!(
        described,
        json!({
            "leaf": {
                "path": "graph reach",
                "description": "A stand-in leaf.",
                "template": "importa graph reach <name>",
                "parameters": {},
                "result": {},
                "examples": ["importa graph reach a"],
                "effect": "read",
                "errors": [{
                    "reason": "unknown_option",
                    "code": "usage",
                    "exit_class": 2,
                    "fix": "Give only options that the command takes: its description lists its own, and the list of every leaf gives those that every command takes."
                }]
            }
        })
    );
    let keys: Vec<&str> = described["leaf"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "path",
            "description",
            "template",
            "parameters",
            "result",
            "examples",
            "effect",
            "errors"
        ]
    );
    assert!(meets_the_schema(&described));
    let mut signalling = described.clone();
    signalling["leaf"]["effect"] = json!("signal");
    assert!(!meets_the_schema(&signalling));
}

/// No object of a description is closed in the schema: a field added inside any of them still meets it.
///
/// Scenario: the description of a tree and that of a leaf are checked against `schemas/description.v1.json` with a field that version 1 does not name added, one at a time, beside `tree`, inside `tree`, inside a leaf of the tree, inside an option, beside `leaf`, inside `leaf`, and inside a refusal that the leaf lists.
///
/// Expected behavior:
/// - each of the seven descriptions is valid.
#[test]
fn no_object_of_a_description_is_closed_in_the_schema() {
    let tree = Description::Tree(Tree {
        leaves: vec![TreeEntry {
            path: "describe".to_owned(),
            description: "Describes.".to_owned(),
        }],
        options: vec![TreeOption {
            name: "--human".to_owned(),
            description: "Renders.".to_owned(),
        }],
    })
    .value();
    let leaf = Description::Leaf(Box::new(leaf())).value();
    let added = json!(1);

    let mut later = Vec::new();
    for pointer in ["", "/tree", "/tree/leaves/0", "/tree/options/0"] {
        let mut described = tree.clone();
        let object = described
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap();
        object.insert("added_later".to_owned(), added.clone());
        later.push(described);
    }
    for pointer in ["", "/leaf", "/leaf/errors/0"] {
        let mut described = leaf.clone();
        let object = described
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap();
        object.insert("added_later".to_owned(), added.clone());
        later.push(described);
    }

    assert_eq!(later.len(), 7);
    for described in later {
        assert!(meets_the_schema(&described), "{described}");
    }
}

/// The three effects are spelt `read`, `write` and `destructive`.
///
/// Scenario: every effect is asked for its name.
///
/// Expected behavior:
/// - the names are `read`, `write` and `destructive`, in order of consequence.
#[test]
fn the_three_effects_are_spelt_read_write_and_destructive() {
    let names: Vec<&str> = Effect::ALL.iter().map(|effect| effect.name()).collect();

    assert_eq!(names, ["read", "write", "destructive"]);
}
