// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tool is one build, alone and in the whole workspace. A crate of the
//! workspace switches `serde_json`'s `preserve_order` on, and cargo then
//! builds `serde_json` with it for every crate of a whole-workspace build;
//! the tool's manifest states the feature too, so that `cargo nextest run -p
//! xtask` on a laptop and the stage `nextest` of `verify` run these tests on
//! the same code.

use serde_json::{Map, Value};

/// A JSON map is read back in the order it was built in, in every build of
/// the tool.
///
/// Scenario: a map is built with the keys `zeta`, `alpha` and `mid`, in that
/// order; and a document whose keys stand in that order is parsed.
///
/// Expected behavior:
/// - the keys of each are read back as `zeta`, `alpha`, `mid`: the order
///   given, and not the order of the alphabet, which a build of the tool
///   with `preserve_order` off gives.
#[test]
fn a_json_map_is_read_back_in_the_order_it_was_built_in() {
    let mut built = Map::new();
    for key in ["zeta", "alpha", "mid"] {
        built.insert(key.to_owned(), Value::Null);
    }
    let parsed: Value =
        serde_json::from_str(r#"{"zeta":1,"alpha":2,"mid":3}"#).expect("the document parses");
    let keys = |map: &Map<String, Value>| -> Vec<String> { map.keys().cloned().collect() };

    assert_eq!(keys(&built), ["zeta", "alpha", "mid"]);
    assert_eq!(
        parsed.as_object().map(keys),
        Some(vec![
            "zeta".to_owned(),
            "alpha".to_owned(),
            "mid".to_owned()
        ])
    );
}
