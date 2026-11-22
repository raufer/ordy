// SPDX-License-Identifier: MIT OR Apache-2.0
//! The formats that a folder of schemas publishes: each judged by the format that its schema states, wherever it stands.

use serde_json::{Value, json};

use crate::{OUTPUT_SCHEMA, published};

/// Returns the committed schema of an output, as its file holds it.
fn committed() -> Value {
    serde_json::from_str(OUTPUT_SCHEMA).unwrap()
}

/// Returns the object at `pointer` of `schema`, to plant a change in.
fn at<'a>(schema: &'a mut Value, pointer: &str) -> &'a mut serde_json::Map<String, Value> {
    schema
        .pointer_mut(pointer)
        .and_then(Value::as_object_mut)
        .unwrap()
}

/// A format is judged by its `$id` wherever its schema stands, and one that the new schemas no longer publish is a break.
///
/// Scenario: the committed schemas of a folder, the output's at `output.v1.json`, are judged against new ones: the same schema moved to `line.v1.json`; that moved schema with the result's `args` removed; no schema; the first version kept beside a second, whose `$id` is `output.v2`; then a schema that states no `$id`, known by its file's name, against a folder that holds none of that name.
///
/// Expected behavior:
/// - the schema moved gives no break;
/// - the schema moved with `args` removed gives the break at `line.v1.json`: `` the property `args` of `#/$defs/Result` is removed ``;
/// - no schema gives the break at `output.v1.json`: `` the format `output.v1`, which the committed schemas publish, is no longer published, and a reader of it loses it ``;
/// - the second version beside the first gives no break;
/// - the schema with no `$id` is the format `plain`, its file's name without `.json`, which is no longer published.
#[test]
fn a_format_is_judged_by_its_id_wherever_it_stands_and_one_no_longer_published_is_a_break() {
    let named = |name: &str, schema: &Value| (name.to_owned(), schema.clone());
    let base = [named("output.v1.json", &committed())];
    let mut narrowed = committed();
    at(&mut narrowed, "/$defs/Result/properties").remove("args");
    let mut second = committed();
    second["$id"] = json!("output.v2");

    assert_eq!(
        published(&base, &[named("line.v1.json", &committed())]),
        Vec::new()
    );
    assert_eq!(
        published(&base, &[named("line.v1.json", &narrowed)]),
        [(
            "line.v1.json".to_owned(),
            "the property `args` of `#/$defs/Result` is removed".to_owned()
        )]
    );
    assert_eq!(
        published(&base, &[]),
        [(
            "output.v1.json".to_owned(),
            "the format `output.v1`, which the committed schemas publish, is no longer published, and a reader of it loses it".to_owned()
        )]
    );
    assert_eq!(
        published(
            &base,
            &[
                named("output.v1.json", &committed()),
                named("output.v2.json", &second)
            ]
        ),
        Vec::new()
    );
    assert_eq!(
        published(&[named("plain.json", &json!({}))], &[named("other.json", &json!({}))]),
        [(
            "plain.json".to_owned(),
            "the format `plain`, which the committed schemas publish, is no longer published, and a reader of it loses it".to_owned()
        )]
    );
}
